# monkeytype-rs

A native Rust GUI application that mimics the [MonkeyType](https://monkeytype.com/) typing test website.

## Build

```bash
cargo build --release
```

Run:
```bash
./target/release/monkeytype-rs
```

## Features

- **Test modes**: time, words, quote (all/medium/long/thicc), zen, custom
- **187 themes** from MonkeyType's theme.json
- **Word lists** and quotes from upstream MonkeyType
- **Smooth cursor animation** with fast transition after space
- **Results page** with WPM/acc chart and secondary stats
- **History page** with past test results
- **Settings page** with theme picker, caret/font options
- Local storage (`config.json`, `history.json`) in `~/.config/monkeytype-rs/`

## Controls

- **Tab** - Quick restart (restart test)
- **Esc** - Finish/stop test
- **Backspace** - Go back to previous word
- **Space** - Continue to next word

## QA Screenshot Testing

```bash
MT_AUTOTYPE="the quick brown fox" MT_SHOT="/tmp/shot.png@400" timeout 5 ./target/release/monkeytype-rs
```

Environment variables:
- `MT_MODE` - Test mode (time|words|quote|zen|custom)
- `MT_TIME` - Test duration in seconds
- `MT_WORDS` - Word count for words mode
- `MT_AUTOTYPE` - Text to type automatically
- `MT_SHOT="path@delay"` - Screenshot at specified delay (ms)
- `MT_SCREEN` - Start on specific screen (history|settings)

## License

This project is for educational purposes and is not affiliated with MonkeyType.