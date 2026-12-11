use base64::{Engine, engine::general_purpose::STANDARD};
use image::{ImageEncoder, ImageFormat, RgbaImage, codecs::png::PngEncoder};
use std::{env, error::Error, fs::File, io::Write, path::Path};

const USAGE: &str = "pixdiff BEFORE.png AFTER.png -o REPORT.html";

fn png(path: &Path) -> Result<RgbaImage, Box<dyn Error>> {
    Ok(image::ImageReader::with_format(
        std::io::BufReader::new(File::open(path)?),
        ImageFormat::Png,
    )
    .decode()?
    .into_rgba8())
}

fn overlay(before: &RgbaImage, after: &RgbaImage) -> (RgbaImage, usize) {
    let mut mask = RgbaImage::new(after.width(), after.height());
    let mut changed = 0;
    for ((a, b), pixel) in before.pixels().zip(after.pixels()).zip(mask.pixels_mut()) {
        if a != b {
            *pixel = image::Rgba([255, 58, 93, 215]);
            changed += 1;
        }
    }
    (mask, changed)
}

fn data(image: &RgbaImage) -> Result<String, image::ImageError> {
    let mut bytes = Vec::new();
    PngEncoder::new(&mut bytes).write_image(
        image.as_raw(),
        image.width(),
        image.height(),
        image::ExtendedColorType::Rgba8,
    )?;
    Ok(STANDARD.encode(bytes))
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [before, after, flag, output] = args.as_slice() else {
        return Err(USAGE.into());
    };
    if flag != "-o" {
        return Err(USAGE.into());
    }
    let before = png(Path::new(before))?;
    let after = png(Path::new(after))?;
    if before.dimensions() != after.dimensions() {
        return Err(format!(
            "different sizes: {}×{} vs {}×{}",
            before.width(),
            before.height(),
            after.width(),
            after.height()
        )
        .into());
    }
    let (mask, changed) = overlay(&before, &after);
    let total = u64::from(after.width()) * u64::from(after.height());
    let report = include_str!("report.html")
        .replace(
            "{{SIZE}}",
            &format!("{} × {}", after.width(), after.height()),
        )
        .replace("{{COUNT}}", &format!("{changed} / {total} pixels changed"))
        .replace("{{BEFORE}}", &data(&before)?)
        .replace("{{AFTER}}", &data(&after)?)
        .replace("{{MASK}}", &data(&mask)?);
    File::create_new(output)?.write_all(report.as_bytes())?;
    println!("{changed} / {total} pixels changed");
    Ok(())
}

fn main() -> std::process::ExitCode {
    if env::args_os().nth(1).is_some_and(|arg| arg == "--help") {
        println!("{USAGE}");
        return std::process::ExitCode::SUCCESS;
    }
    if let Err(error) = run() {
        eprintln!("pixdiff: {error}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
