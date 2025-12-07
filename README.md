# gif2ascii

A fast Rust CLI tool to convert GIF animations to ASCII art text files.

## Installation

```bash
cargo build --release
```

The binary will be available at `./target/release/gif2ascii`.

## Usage

```bash
gif2ascii -i <INPUT> -o <OUTPUT> [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-i, --input <FILE>` | Input GIF file path | required |
| `-o, --output <FILE>` | Output text file path | required |
| `-w, --width <NUM>` | Width of output in characters | 80 |
| `-d, --detail <1-5>` | Detail level (character set complexity) | 3 |
| `-f, --fps <NUM>` | Target FPS (0 = use all frames) | 0 |
| `--invert` | Invert brightness (for dark backgrounds) | off |

### Examples

```bash
# Basic conversion with defaults
gif2ascii -i animation.gif -o output.txt

# High detail, wider output
gif2ascii -i animation.gif -o output.txt -w 120 -d 5

# Reduce framerate and invert for dark terminals
gif2ascii -i animation.gif -o output.txt -f 10 --invert

# Minimal detail for smaller file size
gif2ascii -i animation.gif -o output.txt -d 1 -w 60
```

## Detail Levels

The detail level controls which character set is used for rendering:

| Level | Characters | Best For |
|-------|------------|----------|
| 1 | ` .#` | Simple shapes, small files |
| 2 | ` .-+#` | Basic outlines |
| 3 | ` .:-=+*#%@` | General use |
| 4 | 70 chars | Detailed images |
| 5 | 70 chars (reversed) | Maximum detail |

## Output Format

The output text file contains:

```
=== GIF to ASCII ===
Source: "input.gif"
Width: 80 characters
Detail level: 3
Total frames: 24 (showing 24)
====================

--- Frame 1 ---
[ASCII art frame]

--- Frame 2 ---
[ASCII art frame]

...
```

## License

MIT
