use clap::Parser;
use gif::DecodeOptions;
use image::{imageops::FilterType, DynamicImage, Rgba, RgbaImage};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

/// Convert GIF files to ASCII art text files
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input GIF file path
    #[arg(short, long)]
    input: PathBuf,

    /// Output text file path
    #[arg(short, long)]
    output: PathBuf,

    /// Width of ASCII output in characters (height is calculated to maintain aspect ratio)
    #[arg(short, long, default_value_t = 80)]
    width: u32,

    /// Detail level: 1 (low) to 5 (high) - controls the character set used
    #[arg(short, long, default_value_t = 3, value_parser = clap::value_parser!(u8).range(1..=5))]
    detail: u8,

    /// Target FPS - skip frames to achieve this framerate (0 = use all frames)
    #[arg(short, long, default_value_t = 0)]
    fps: u32,

    /// Invert brightness (for dark backgrounds)
    #[arg(long, default_value_t = false)]
    invert: bool,
}

/// Character sets for different detail levels (from sparse to detailed)
const CHARSET_1: &str = " .#";
const CHARSET_2: &str = " .-+#";
const CHARSET_3: &str = " .:-=+*#%@";
const CHARSET_4: &str = " .'`^\",:;Il!i><~+_-?][}{1)(|/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$";
const CHARSET_5: &str = "$@B%8&WM#*oahkbdpqwmZO0QLCJUYXzcvunxrjft/\\|()1{}[]?-_+~<>i!lI;:,\"^`'. ";

fn get_charset(detail: u8, invert: bool) -> Vec<char> {
    let charset = match detail {
        1 => CHARSET_1,
        2 => CHARSET_2,
        3 => CHARSET_3,
        4 => CHARSET_4,
        5 => CHARSET_5,
        _ => CHARSET_3,
    };

    let chars: Vec<char> = charset.chars().collect();
    if invert {
        chars.into_iter().rev().collect()
    } else {
        chars
    }
}

fn pixel_to_ascii(pixel: Rgba<u8>, charset: &[char]) -> char {
    let Rgba([r, g, b, a]) = pixel;

    // If mostly transparent, use space
    if a < 128 {
        return ' ';
    }

    // Calculate luminance using standard weights
    let luminance = 0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64;
    let normalized = luminance / 255.0;

    let index = (normalized * (charset.len() - 1) as f64).round() as usize;
    charset[index.min(charset.len() - 1)]
}

fn image_to_ascii(img: &RgbaImage, width: u32, charset: &[char]) -> String {
    let (orig_width, orig_height) = img.dimensions();

    // Calculate height maintaining aspect ratio (characters are ~2x taller than wide)
    let aspect_ratio = orig_height as f64 / orig_width as f64;
    let height = ((width as f64 * aspect_ratio) / 2.0).round() as u32;

    // Resize image
    let dynamic_img = DynamicImage::ImageRgba8(img.clone());
    let resized = dynamic_img.resize_exact(width, height, FilterType::Lanczos3);
    let resized_rgba = resized.to_rgba8();

    let mut result = String::with_capacity((width as usize + 1) * height as usize);

    for y in 0..height {
        for x in 0..width {
            let pixel = resized_rgba.get_pixel(x, y);
            result.push(pixel_to_ascii(*pixel, charset));
        }
        result.push('\n');
    }

    result
}

fn decode_gif_frames(path: &PathBuf) -> Result<(Vec<RgbaImage>, Vec<u16>), Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let mut options = DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);

    let mut decoder = options.read_info(file)?;
    let mut frames = Vec::new();
    let mut delays = Vec::new();

    let width = decoder.width() as u32;
    let height = decoder.height() as u32;

    // Canvas to accumulate frames (GIFs can have disposal methods)
    let mut canvas = RgbaImage::new(width, height);

    while let Some(frame) = decoder.read_next_frame()? {
        let frame_delay = frame.delay; // in centiseconds (1/100th of a second)
        delays.push(frame_delay);

        let frame_x = frame.left as u32;
        let frame_y = frame.top as u32;
        let frame_width = frame.width as u32;
        let frame_height = frame.height as u32;

        // Copy frame data onto canvas
        for y in 0..frame_height {
            for x in 0..frame_width {
                let idx = ((y * frame_width + x) * 4) as usize;
                if idx + 3 < frame.buffer.len() {
                    let pixel = Rgba([
                        frame.buffer[idx],
                        frame.buffer[idx + 1],
                        frame.buffer[idx + 2],
                        frame.buffer[idx + 3],
                    ]);

                    let canvas_x = frame_x + x;
                    let canvas_y = frame_y + y;

                    if canvas_x < width && canvas_y < height {
                        // Only overwrite if not transparent
                        if pixel[3] > 0 {
                            canvas.put_pixel(canvas_x, canvas_y, pixel);
                        }
                    }
                }
            }
        }

        frames.push(canvas.clone());
    }

    Ok((frames, delays))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    println!("Reading GIF: {:?}", args.input);

    let (frames, delays) = decode_gif_frames(&args.input)?;

    if frames.is_empty() {
        return Err("No frames found in GIF".into());
    }

    println!("Found {} frames", frames.len());

    let charset = get_charset(args.detail, args.invert);

    // Calculate frame skipping based on target FPS
    let skip_factor = if args.fps > 0 && !delays.is_empty() {
        // Average delay in seconds
        let avg_delay = delays.iter().map(|&d| d as f64).sum::<f64>() / delays.len() as f64 / 100.0;
        let source_fps = 1.0 / avg_delay;
        (source_fps / args.fps as f64).max(1.0) as usize
    } else {
        1
    };

    let output_file = File::create(&args.output)?;
    let mut writer = BufWriter::new(output_file);

    let frame_count = frames.len();
    let output_frame_count = (frame_count + skip_factor - 1) / skip_factor;

    writeln!(writer, "=== GIF to ASCII ===")?;
    writeln!(writer, "Source: {:?}", args.input)?;
    writeln!(writer, "Width: {} characters", args.width)?;
    writeln!(writer, "Detail level: {}", args.detail)?;
    writeln!(writer, "Total frames: {} (showing {})", frame_count, output_frame_count)?;
    writeln!(writer, "====================")?;
    writeln!(writer)?;

    let mut shown = 0;
    for (i, frame) in frames.iter().enumerate() {
        if i % skip_factor != 0 {
            continue;
        }

        shown += 1;
        let ascii_frame = image_to_ascii(frame, args.width, &charset);

        writeln!(writer, "--- Frame {} ---", shown)?;
        write!(writer, "{}", ascii_frame)?;
        writeln!(writer)?;

        print!("\rProcessing frame {}/{}", shown, output_frame_count);
        std::io::stdout().flush()?;
    }

    println!("\nDone! Output written to {:?}", args.output);

    Ok(())
}
