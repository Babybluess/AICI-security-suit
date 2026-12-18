# Records scripts/demo.sh to an MP4 with VHS (https://github.com/charmbracelet/vhs).
# Run from the repo root: vhs scripts/demo.tape
Output demo-video/ballast-demo.mp4

Set Shell "bash"
Set FontSize 15
Set Width 1440
Set Height 900
Set Padding 24
Set TypingSpeed 35ms
Set Theme "Dracula"

Hide
Type "export PS1='$ ' DEMO_PAUSE=1.6 && clear"
Enter
Show

Sleep 800ms
Type "scripts/demo.sh"
Sleep 600ms
Enter
Wait+Screen@180s /All checks passed|Some checks failed/
Sleep 5s
