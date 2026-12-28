use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn blend_pixel(dst: &mut [u8], r: f32, g: f32, b: f32, a: f32) {
    let inv = 1.0 - a;
    dst[0] = ((r * a + (dst[0] as f32 / 255.0) * inv) * 255.0).clamp(0.0, 255.0) as u8;
    dst[1] = ((g * a + (dst[1] as f32 / 255.0) * inv) * 255.0).clamp(0.0, 255.0) as u8;
    dst[2] = ((b * a + (dst[2] as f32 / 255.0) * inv) * 255.0).clamp(0.0, 255.0) as u8;
    let out_a = (a + (dst[3] as f32 / 255.0) * inv).clamp(0.0, 1.0);
    dst[3] = (out_a * 255.0) as u8;
}

fn sdf_rounded_box(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, rad: f32) -> f32 {
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let hx = (w * 0.5 - rad).max(0.0);
    let hy = (h * 0.5 - rad).max(0.0);
    let dx = (px - cx).abs() - hx;
    let dy = (py - cy).abs() - hy;
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    let inside = dx.max(dy).min(0.0);
    outside + inside - rad
}

/// Renders the RbxMulti stacked-layers brand icon at `size x size` RGBA with smooth anti-aliasing.
fn render_icon_rgba(size: u32) -> Vec<u8> {
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;
    let aa = (1.15 / s).max(0.006);

    // Normalized 0..1 coordinates
    let layer_s = 0.44;
    let layer_r = 0.09;
    let ox = 0.14;
    let oy = 0.14;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;
            let idx = ((y * size + x) * 4) as usize;
            let px = &mut pixels[idx..idx + 4];

            // Outer dark navy rounded badge with subtle cyan rim
            let d_bg = sdf_rounded_box(u, v, 0.04, 0.04, 0.92, 0.92, 0.22);
            if d_bg < aa {
                let cov = ((aa - d_bg) / (2.0 * aa)).clamp(0.0, 1.0);
                // Slight vertical gradient #131D33 -> #0B101B
                let t = v;
                let r = 0.075 * (1.0 - t) + 0.043 * t;
                let g = 0.115 * (1.0 - t) + 0.063 * t;
                let b = 0.200 * (1.0 - t) + 0.106 * t;
                blend_pixel(px, r, g, b, cov);

                // Subtle glowing border
                let rim = (d_bg.abs() - 0.018).max(0.0);
                if d_bg < 0.0 && d_bg > -0.045 {
                    let rim_cov = ((0.045 + d_bg) / 0.045).clamp(0.0, 1.0) * (1.0 - rim * 20.0).clamp(0.0, 1.0);
                    blend_pixel(px, 0.220, 0.741, 0.973, rim_cov * 0.55);
                }
            }

            // Back layer (Indigo #6366F1)
            let d1 = sdf_rounded_box(u, v, ox + 0.28, oy + 0.00, layer_s, layer_s, layer_r);
            if d1 < aa {
                let cov = ((aa - d1) / (2.0 * aa)).clamp(0.0, 1.0);
                blend_pixel(px, 0.388, 0.400, 0.945, cov);
            }

            // Middle layer (Cyan #38BDF8)
            let d2 = sdf_rounded_box(u, v, ox + 0.14, oy + 0.14, layer_s, layer_s, layer_r);
            if d2 < aa {
                let cov = ((aa - d2) / (2.0 * aa)).clamp(0.0, 1.0);
                blend_pixel(px, 0.220, 0.741, 0.973, cov);
            }

            // Front layer (Emerald #10B981)
            let d3 = sdf_rounded_box(u, v, ox + 0.00, oy + 0.28, layer_s, layer_s, layer_r);
            if d3 < aa {
                let cov = ((aa - d3) / (2.0 * aa)).clamp(0.0, 1.0);
                blend_pixel(px, 0.063, 0.725, 0.506, cov);
            }

            // Center dark dot inside front layer
            let cx = ox + layer_s * 0.5;
            let cy = oy + 0.28 + layer_s * 0.5;
            let dist = ((u - cx).powi(2) + (v - cy).powi(2)).sqrt() - (layer_s * 0.20);
            if dist < aa {
                let cov = ((aa - dist) / (2.0 * aa)).clamp(0.0, 1.0);
                blend_pixel(px, 0.059, 0.086, 0.145, cov);
            }
        }
    }

    pixels
}

fn encode_ico_dib_entry(size: u32, rgba: &[u8]) -> Vec<u8> {
    let w = size;
    let h = size;
    let xor_size = (w * h * 4) as usize;
    let and_row_bytes = (((w + 31) / 32) * 4) as usize;
    let and_size = and_row_bytes * (h as usize);

    let mut out = Vec::with_capacity(40 + xor_size + and_size);
    // BITMAPINFOHEADER (40 bytes)
    out.extend_from_slice(&40u32.to_le_bytes()); // biSize
    out.extend_from_slice(&(w as i32).to_le_bytes()); // biWidth
    out.extend_from_slice(&((h * 2) as i32).to_le_bytes()); // biHeight (XOR + AND)
    out.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    out.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    out.extend_from_slice(&0u32.to_le_bytes()); // biCompression = BI_RGB
    out.extend_from_slice(&(xor_size as u32).to_le_bytes()); // biSizeImage
    out.extend_from_slice(&0i32.to_le_bytes()); // biXPelsPerMeter
    out.extend_from_slice(&0i32.to_le_bytes()); // biYPelsPerMeter
    out.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    out.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant

    // XOR bitmap: bottom-up BGRA
    for y in (0..h).rev() {
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            out.push(rgba[idx + 2]); // B
            out.push(rgba[idx + 1]); // G
            out.push(rgba[idx]); // R
            out.push(rgba[idx + 3]); // A
        }
    }

    // AND mask: bottom-up 1bpp (bit=1 where transparent)
    for y in (0..h).rev() {
        let mut row = vec![0u8; and_row_bytes];
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            if rgba[idx + 3] < 128 {
                row[(x / 8) as usize] |= 0x80 >> (x % 8);
            }
        }
        out.extend_from_slice(&row);
    }

    out
}

fn build_multi_size_ico(sizes: &[u32]) -> Vec<u8> {
    let entries: Vec<(u32, Vec<u8>)> = sizes
        .iter()
        .map(|&sz| {
            let rgba = render_icon_rgba(sz);
            (sz, encode_ico_dib_entry(sz, &rgba))
        })
        .collect();

    let count = entries.len() as u16;
    let header_size = 6usize + (entries.len() * 16);
    let mut ico = Vec::new();
    // ICONDIR
    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // type = 1 (icon)
    ico.extend_from_slice(&count.to_le_bytes());

    let mut offset = header_size as u32;
    for (sz, data) in &entries {
        let dim_byte = if *sz >= 256 { 0u8 } else { *sz as u8 };
        ico.push(dim_byte); // bWidth
        ico.push(dim_byte); // bHeight
        ico.push(0); // bColorCount
        ico.push(0); // bReserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // wPlanes
        ico.extend_from_slice(&32u16.to_le_bytes()); // wBitCount
        ico.extend_from_slice(&(data.len() as u32).to_le_bytes()); // dwBytesInRes
        ico.extend_from_slice(&offset.to_le_bytes()); // dwImageOffset
        offset += data.len() as u32;
    }

    for (_, data) in entries {
        ico.extend_from_slice(&data);
    }
    ico
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(output) = Command::new("where").arg("rc.exe").output() {
        if output.status.success() {
            let s = String::from_utf8_lossy(&output.stdout);
            if let Some(first) = s.lines().next() {
                let p = PathBuf::from(first.trim());
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }

    let kits_root = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(read_dir) = fs::read_dir(kits_root) {
        let mut versions: Vec<PathBuf> = read_dir
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        for dir in versions.into_iter().rev() {
            let cand = dir.join("x64").join("rc.exe");
            if cand.is_file() {
                return Some(cand);
            }
            let cand86 = dir.join("x86").join("rc.exe");
            if cand86.is_file() {
                return Some(cand86);
            }
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let ico_path = out_dir.join("app_icon.ico");
    let rc_path = out_dir.join("app_icon.rc");
    let res_path = out_dir.join("app_icon.res");

    let ico_bytes = build_multi_size_ico(&[16, 32, 48, 64, 256]);
    fs::write(&ico_path, &ico_bytes).expect("failed to write app_icon.ico");

    let ico_escaped = ico_path.display().to_string().replace('\\', "\\\\");
    let rc_content = format!("1 ICON \"{}\"\r\n", ico_escaped);
    fs::write(&rc_path, rc_content).expect("failed to write app_icon.rc");

    if let Some(rc_exe) = find_rc_exe() {
        let status = Command::new(&rc_exe)
            .arg("/nologo")
            .arg("/fo")
            .arg(&res_path)
            .arg(&rc_path)
            .status();
        match status {
            Ok(s) if s.success() && res_path.is_file() => {
                println!("cargo:rustc-link-arg={}", res_path.display());
            }
            _ => {
                println!("cargo:warning=rc.exe failed to compile app_icon.rc");
            }
        }
    } else {
        println!("cargo:warning=Windows SDK rc.exe not found; executable icon not embedded");
    }
}
