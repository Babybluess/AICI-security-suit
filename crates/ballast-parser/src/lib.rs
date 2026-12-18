//! Turns Rust source into a [`ProgramModel`].
//!
//! The analyzer MVP (roadmap step 2) works on the syntax tree only (`syn`): it reads Anchor
//! `#[derive(Accounts)]` structs and a few facts from function bodies. Type
//! resolution through rust-analyzer comes later (see ROADMAP.md).

use anyhow::{Context, Result};
use ballast_core::{
    AccountAttrs, AccountField, AccountTy, AccountsStruct, BodyFact, BodyFactKind, Location,
    ProgramModel,
};
use proc_macro2::{Spacing, Span, TokenStream, TokenTree};
use std::path::{Path, PathBuf};
use syn::visit::Visit;
use syn::{Attribute, Fields, GenericArgument, ItemStruct, Meta, PathArguments, Type};
use walkdir::WalkDir;

/// Parse every `.rs` file under `root` (a file or a directory).
pub fn parse_path(root: &Path) -> Result<ProgramModel> {
    let mut model = ProgramModel::default();
    for file in rust_files(root) {
        let src = std::fs::read_to_string(&file)
            .with_context(|| format!("reading {}", file.display()))?;
        let one =
            parse_source(&file, &src).with_context(|| format!("parsing {}", file.display()))?;
        model.merge(one);
    }
    Ok(model)
}

/// Parse one file's source. `path` is only used for locations.
pub fn parse_source(path: &Path, src: &str) -> Result<ProgramModel> {
    let ast = syn::parse_file(src)?;
    let mut v = Collector {
        path: path.to_path_buf(),
        model: ProgramModel::default(),
    };
    v.visit_file(&ast);
    v.model.files.push(path.to_path_buf());
    Ok(v.model)
}

/// All `.rs` files under `root`, skipping build output and hidden folders.
pub fn rust_files(root: &Path) -> Vec<PathBuf> {
    if root.is_file() {
        return vec![root.to_path_buf()];
    }
    let mut out: Vec<PathBuf> = WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            e.depth() == 0 || !(name == "target" || name == "node_modules" || name.starts_with('.'))
        })
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file() && e.path().extension().is_some_and(|x| x == "rs"))
        .map(|e| e.into_path())
        .collect();
    out.sort();
    out
}

struct Collector {
    path: PathBuf,
    model: ProgramModel,
}

impl Collector {
    fn loc(&self, span: Span) -> Location {
        let start = span.start();
        Location {
            file: self.path.clone(),
            line: start.line,
            column: start.column + 1,
        }
    }
}

impl<'ast> Visit<'ast> for Collector {
    fn visit_item_struct(&mut self, item: &'ast ItemStruct) {
        if derives_accounts(&item.attrs) {
            if let Fields::Named(named) = &item.fields {
                let fields = named
                    .named
                    .iter()
                    .filter_map(|f| {
                        let ident = f.ident.as_ref()?;
                        Some(AccountField {
                            name: ident.to_string(),
                            ty: account_ty(&f.ty),
                            attrs: account_attrs(&f.attrs),
                            has_check_doc: has_check_doc(&f.attrs),
                            location: self.loc(ident.span()),
                        })
                    })
                    .collect();
                self.model.accounts_structs.push(AccountsStruct {
                    name: item.ident.to_string(),
                    fields,
                    location: self.loc(item.ident.span()),
                });
            }
        }
        syn::visit::visit_item_struct(self, item);
    }

    fn visit_expr_field(&mut self, e: &'ast syn::ExprField) {
        if let syn::Member::Named(id) = &e.member {
            if id == "remaining_accounts" {
                let location = self.loc(id.span());
                self.model.body_facts.push(BodyFact {
                    kind: BodyFactKind::RemainingAccounts,
                    location,
                });
            }
        }
        syn::visit::visit_expr_field(self, e);
    }

    fn visit_expr_call(&mut self, e: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*e.func {
            if let Some(last) = p.path.segments.last() {
                if last.ident == "create_program_address" {
                    let location = self.loc(last.ident.span());
                    self.model.body_facts.push(BodyFact {
                        kind: BodyFactKind::CreateProgramAddress,
                        location,
                    });
                }
            }
        }
        syn::visit::visit_expr_call(self, e);
    }
}

fn derives_accounts(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("derive")
            && a.meta
                .require_list()
                .map(|l| {
                    l.tokens
                        .to_string()
                        .split(',')
                        .any(|t| t.trim() == "Accounts")
                })
                .unwrap_or(false)
    })
}

fn has_check_doc(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("doc")
            && matches!(&a.meta, Meta::NameValue(nv) if quote_str(&nv.value).contains("CHECK"))
    })
}

fn quote_str(e: &syn::Expr) -> String {
    match e {
        syn::Expr::Lit(l) => match &l.lit {
            syn::Lit::Str(s) => s.value(),
            _ => String::new(),
        },
        _ => String::new(),
    }
}

/// Map a field type to [`AccountTy`], looking through `Box<..>` and `Option<..>`.
fn account_ty(ty: &Type) -> AccountTy {
    let Type::Path(tp) = ty else {
        return AccountTy::Other(String::from("non-path type"));
    };
    let Some(seg) = tp.path.segments.last() else {
        return AccountTy::Other(String::new());
    };
    let name = seg.ident.to_string();
    let inner = first_type_arg(&seg.arguments);
    match name.as_str() {
        "Box" | "Option" => inner.map(account_ty).unwrap_or(AccountTy::Other(name)),
        "Signer" => AccountTy::Signer,
        "SystemAccount" => AccountTy::SystemAccount,
        "AccountInfo" => AccountTy::AccountInfo,
        "UncheckedAccount" => AccountTy::UncheckedAccount,
        "Account" => AccountTy::Account(type_name(inner)),
        "AccountLoader" => AccountTy::AccountLoader(type_name(inner)),
        "Program" => AccountTy::Program(type_name(inner)),
        "Interface" | "InterfaceAccount" => AccountTy::Interface(type_name(inner)),
        "Sysvar" => AccountTy::Sysvar(type_name(inner)),
        _ => AccountTy::Other(name),
    }
}

fn first_type_arg(args: &PathArguments) -> Option<&Type> {
    let PathArguments::AngleBracketed(ab) = args else {
        return None;
    };
    ab.args.iter().find_map(|a| match a {
        GenericArgument::Type(t) => Some(t),
        _ => None,
    })
}

fn type_name(ty: Option<&Type>) -> String {
    match ty {
        Some(Type::Path(tp)) => tp
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// Parse all `#[account(...)]` attributes on a field.
fn account_attrs(attrs: &[Attribute]) -> AccountAttrs {
    let mut out = AccountAttrs::default();
    for a in attrs.iter().filter(|a| a.path().is_ident("account")) {
        let Ok(list) = a.meta.require_list() else {
            continue;
        };
        for item in split_top_level_commas(list.tokens.clone()) {
            let (key, value) = key_value(&item);
            match key.as_str() {
                "mut" => out.mutable = true,
                "signer" => out.signer = true,
                "init" => out.init = true,
                "init_if_needed" => out.init_if_needed = true,
                "zero" => out.init = true,
                "owner" => out.owner = value,
                "address" => out.address = value,
                "seeds" => out.seeds = true,
                "bump" => out.bump = true,
                "has_one" => out.has_one.extend(value),
                "constraint" => out.constraints.extend(value),
                "close" => out.close = value,
                _ => {}
            }
        }
    }
    out
}

/// Split `a, b = c, d = [x, y]` into its top-level items. Commas inside
/// brackets are already nested in `Group`s, so only top-level ones split.
fn split_top_level_commas(ts: TokenStream) -> Vec<Vec<TokenTree>> {
    let mut items = vec![Vec::new()];
    for tt in ts {
        match &tt {
            TokenTree::Punct(p) if p.as_char() == ',' => items.push(Vec::new()),
            _ => items.last_mut().expect("non-empty").push(tt),
        }
    }
    items.retain(|i| !i.is_empty());
    items
}

/// Read `key` or `key = value` from one attribute item. Keys may be paths such
/// as `token::mint`; the value is everything after the first lone `=`.
fn key_value(item: &[TokenTree]) -> (String, Option<String>) {
    let mut key = String::new();
    let mut i = 0;
    while i < item.len() {
        match &item[i] {
            TokenTree::Ident(id) => key.push_str(&id.to_string()),
            TokenTree::Punct(p) if p.as_char() == ':' => key.push(':'),
            TokenTree::Punct(p) if p.as_char() == '=' && p.spacing() == Spacing::Alone => {
                let rest: TokenStream = item[i + 1..].iter().cloned().collect();
                return (key, Some(rest.to_string()));
            }
            _ => break,
        }
        i += 1;
    }
    (key, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(src: &str) -> ProgramModel {
        parse_source(Path::new("t.rs"), src).unwrap()
    }

    #[test]
    fn parses_accounts_struct_and_constraints() {
        let m = model(
            r#"
#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = authority, constraint = vault.amount > 0 @ ErrorCode::Empty)]
    pub vault: Account<'info, Vault>,
    pub authority: Signer<'info>,
    /// CHECK: only used as a lamport destination
    #[account(mut)]
    pub dest: UncheckedAccount<'info>,
    #[account(seeds = [b"cfg", authority.key().as_ref()], bump)]
    pub config: Box<Account<'info, Config>>,
    pub token_program: Program<'info, Token>,
}
"#,
        );
        let s = &m.accounts_structs[0];
        assert_eq!(s.name, "Withdraw");
        assert_eq!(s.fields.len(), 5);
        let vault = &s.fields[0];
        assert!(vault.attrs.mutable);
        assert_eq!(vault.attrs.has_one, vec!["authority".to_string()]);
        assert_eq!(vault.attrs.constraints.len(), 1);
        assert_eq!(vault.ty, AccountTy::Account("Vault".into()));
        assert_eq!(s.fields[1].ty, AccountTy::Signer);
        assert!(s.fields[2].has_check_doc);
        assert_eq!(s.fields[2].ty, AccountTy::UncheckedAccount);
        assert!(s.fields[3].attrs.seeds && s.fields[3].attrs.bump);
        assert_eq!(s.fields[3].ty, AccountTy::Account("Config".into()));
        assert_eq!(s.fields[4].ty, AccountTy::Program("Token".into()));
        assert_eq!(vault.location.line, 5);
    }

    #[test]
    fn finds_body_facts() {
        let m = model(
            r#"
fn handler(ctx: Context<X>, bump: u8) -> Result<()> {
    let extra = &ctx.remaining_accounts;
    let pda = Pubkey::create_program_address(&[b"x", &[bump]], ctx.program_id)?;
    Ok(())
}
"#,
        );
        let kinds: Vec<_> = m.body_facts.iter().map(|f| f.kind).collect();
        assert_eq!(
            kinds,
            vec![
                BodyFactKind::RemainingAccounts,
                BodyFactKind::CreateProgramAddress
            ]
        );
    }
}
