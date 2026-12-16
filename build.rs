use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));
    let sizes: [u32; 4] = [16, 32, 48, 256];
    let mut payloads: Vec<(u32, Vec<u8>)> = Vec::with_capacity(sizes.len());

    for &size in &sizes {
        let rgba = render_vector_badge_rgba(size);
        let payload = if size >= 256 {
            encode_png_rgba(size, size, &rgba)
        } else {
            encode_dib_bgra(size, size, &rgba)
        };
        payloads.push((size, payload));
    }

    let ico_bytes = build_ico_file(&payloads);
    let ico_out = out_dir.join("app.ico");
    fs::write(&ico_out, &ico_bytes).expect("Failed to write OUT_DIR app.ico");

    if let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") {
        let target_ico_dir = PathBuf::from(manifest_dir).join("target");
        let _ = fs::create_dir_all(&target_ico_dir);
        let _ = fs::write(target_ico_dir.join("app.ico"), &ico_bytes);
    }

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os == "windows" && target_env == "msvc" {
        let res_bytes = build_win32_res(&payloads);
        let res_path = out_dir.join("app.res");
        fs::write(&res_path, &res_bytes).expect("Failed to write app.res");
        println!("cargo:rustc-link-arg-bins={}", res_path.display());
    }
}

fn point_to_segment_distance(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let len_sq = vx * vx + vy * vy;
    let t = if len_sq > 1e-6 {
        ((wx * vx + wy * vy) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = px - (ax + t * vx);
    let dy = py - (ay + t * vy);
    (dx * dx + dy * dy).sqrt()
}

fn rounded_box_sdf(px: f32, py: f32, half: f32, radius: f32) -> f32 {
    let qx = (px - 0.5).abs() - (half - radius);
    let qy = (py - 0.5).abs() - (half - radius);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - radius
}

fn sample_vector_badge(nx: f32, ny: f32) -> [f32; 4] {
    let bg_dist = rounded_box_sdf(nx, ny, 0.455, 0.21);
    if bg_dist > 0.012 {
        return [0.0, 0.0, 0.0, 0.0];
    }

    let bg_alpha = (0.5 - bg_dist / 0.012).clamp(0.0, 1.0);
    let grad = ((nx * 0.35) + (ny * 0.85)).clamp(0.0, 1.0);
    let mut r = 0.90 * (1.0 - grad) + 0.62 * grad;
    let mut g = 0.14 * (1.0 - grad) + 0.06 * grad;
    let mut b = 0.19 * (1.0 - grad) + 0.11 * grad;

    let rim_dist = (bg_dist + 0.024).abs();
    if rim_dist < 0.016 {
        let rim_t = (1.0 - rim_dist / 0.016) * 0.42;
        r = r * (1.0 - rim_t) + 0.98 * rim_t;
        g = g * (1.0 - rim_t) + 0.80 * rim_t;
        b = b * (1.0 - rim_t) + 0.28 * rim_t;
    }

    let left_arm = point_to_segment_distance(nx, ny, 0.275, 0.30, 0.485, 0.74);
    let right_arm = point_to_segment_distance(nx, ny, 0.485, 0.74, 0.695, 0.30);
    let v_dist = left_arm.min(right_arm);
    let v_radius = 0.068;
    if v_dist < v_radius + 0.012 {
        let v_cov = ((v_radius + 0.008 - v_dist) / 0.016).clamp(0.0, 1.0);
        r = r * (1.0 - v_cov) + 1.0 * v_cov;
        g = g * (1.0 - v_cov) + 1.0 * v_cov;
        b = b * (1.0 - v_cov) + 1.0 * v_cov;
    }

    let accent_dist = point_to_segment_distance(nx, ny, 0.56, 0.22, 0.69, 0.145);
    let accent_radius = 0.036;
    if accent_dist < accent_radius + 0.012 {
        let a_cov = ((accent_radius + 0.008 - accent_dist) / 0.016).clamp(0.0, 1.0);
        r = r * (1.0 - a_cov) + 0.99 * a_cov;
        g = g * (1.0 - a_cov) + 0.82 * a_cov;
        b = b * (1.0 - a_cov) + 0.22 * a_cov;
    }

    [r, g, b, bg_alpha]
}

fn render_vector_badge_rgba(size: u32) -> Vec<u8> {
    let mut out = vec![0u8; (size * size * 4) as usize];
    let grid = 4u32;
    let inv_samples = 1.0 / ((grid * grid) as f32);
    let inv_size = 1.0 / (size as f32);

    for y in 0..size {
        for x in 0..size {
            let mut acc_r = 0.0f32;
            let mut acc_g = 0.0f32;
            let mut acc_b = 0.0f32;
            let mut acc_a = 0.0f32;

            for sy in 0..grid {
                for sx in 0..grid {
                    let sub_x = (x as f32 + (sx as f32 + 0.5) / (grid as f32)) * inv_size;
                    let sub_y = (y as f32 + (sy as f32 + 0.5) / (grid as f32)) * inv_size;
                    let sample = sample_vector_badge(sub_x, sub_y);
                    acc_r += sample[0] * sample[3];
                    acc_g += sample[1] * sample[3];
                    acc_b += sample[2] * sample[3];
                    acc_a += sample[3];
                }
            }

            let alpha = (acc_a * inv_samples).clamp(0.0, 1.0);
            let (pr, pg, pb) = if acc_a > 1e-5 {
                (
                    (acc_r / acc_a).clamp(0.0, 1.0),
                    (acc_g / acc_a).clamp(0.0, 1.0),
                    (acc_b / acc_a).clamp(0.0, 1.0),
                )
            } else {
                (0.0, 0.0, 0.0)
            };

            let idx = ((y * size + x) * 4) as usize;
            out[idx] = (pr * 255.0 + 0.5) as u8;
            out[idx + 1] = (pg * 255.0 + 0.5) as u8;
            out[idx + 2] = (pb * 255.0 + 0.5) as u8;
            out[idx + 3] = (alpha * 255.0 + 0.5) as u8;
        }
    }

    out
}

fn encode_dib_bgra(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mask_stride = width.div_ceil(32) * 4;
    let pixel_bytes = width * height * 4;
    let mask_bytes = mask_stride * height;
    let mut buf = Vec::with_capacity((40 + pixel_bytes + mask_bytes) as usize);

    buf.extend_from_slice(&40u32.to_le_bytes());
    buf.extend_from_slice(&(width as i32).to_le_bytes());
    buf.extend_from_slice(&((height * 2) as i32).to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&32u16.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&(pixel_bytes + mask_bytes).to_le_bytes());
    buf.extend_from_slice(&0i32.to_le_bytes());
    buf.extend_from_slice(&0i32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());

    for row in (0..height).rev() {
        for col in 0..width {
            let idx = ((row * width + col) * 4) as usize;
            buf.push(rgba[idx + 2]);
            buf.push(rgba[idx + 1]);
            buf.push(rgba[idx]);
            buf.push(rgba[idx + 3]);
        }
    }

    for row in (0..height).rev() {
        let mut row_mask = vec![0u8; mask_stride as usize];
        for col in 0..width {
            let alpha = rgba[((row * width + col) * 4 + 3) as usize];
            if alpha == 0 {
                let byte_idx = (col / 8) as usize;
                let bit_idx = 7 - (col % 8);
                row_mask[byte_idx] |= 1u8 << bit_idx;
            }
        }
        buf.extend_from_slice(&row_mask);
    }

    buf
}

fn crc32_ieee(chunks: &[&[u8]]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for slice in chunks {
        for &byte in *slice {
            crc ^= byte as u32;
            for _ in 0..8 {
                if (crc & 1) != 0 {
                    crc = (crc >> 1) ^ 0xEDB8_8320;
                } else {
                    crc >>= 1;
                }
            }
        }
    }
    !crc
}

fn adler32_checksum(data: &[u8]) -> u32 {
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        s1 = (s1 + (b as u32)) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    (s2 << 16) | s1
}

fn write_png_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    let crc = crc32_ieee(&[tag, data]);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn encode_png_rgba(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(((width * 4 + 1) * height) as usize);
    for y in 0..height {
        raw.push(0u8);
        let start = (y * width * 4) as usize;
        let end = start + (width * 4) as usize;
        raw.extend_from_slice(&rgba[start..end]);
    }

    let mut zlib = Vec::with_capacity(raw.len() + 64);
    zlib.push(0x78);
    zlib.push(0x01);

    let total = raw.len();
    let mut offset = 0usize;
    while offset < total {
        let remain = total - offset;
        let block_len = remain.min(65535);
        let is_final = offset + block_len == total;
        zlib.push(if is_final { 0x01 } else { 0x00 });
        let len_u16 = block_len as u16;
        let nlen_u16 = !len_u16;
        zlib.extend_from_slice(&len_u16.to_le_bytes());
        zlib.extend_from_slice(&nlen_u16.to_le_bytes());
        zlib.extend_from_slice(&raw[offset..offset + block_len]);
        offset += block_len;
    }
    zlib.extend_from_slice(&adler32_checksum(&raw).to_be_bytes());

    let mut png = Vec::with_capacity(zlib.len() + 128);
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    write_png_chunk(&mut png, b"IHDR", &ihdr);
    write_png_chunk(&mut png, b"IDAT", &zlib);
    write_png_chunk(&mut png, b"IEND", &[]);
    png
}

fn build_ico_file(payloads: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let count = payloads.len() as u16;
    let header_len = 6 + (payloads.len() * 16);
    let mut ico = Vec::new();
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&count.to_le_bytes());

    let mut offset = header_len as u32;
    for (size, data) in payloads {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        ico.push(dim);
        ico.push(dim);
        ico.push(0);
        ico.push(0);
        ico.extend_from_slice(&1u16.to_le_bytes());
        ico.extend_from_slice(&32u16.to_le_bytes());
        ico.extend_from_slice(&(data.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }

    for (_, data) in payloads {
        ico.extend_from_slice(data);
    }

    ico
}

fn append_res_record(buf: &mut Vec<u8>, res_type: u16, res_id: u16, lang_id: u16, data: &[u8]) {
    let data_size = data.len() as u32;
    let header_size = 32u32;
    buf.extend_from_slice(&data_size.to_le_bytes());
    buf.extend_from_slice(&header_size.to_le_bytes());
    buf.extend_from_slice(&0xFFFFu16.to_le_bytes());
    buf.extend_from_slice(&res_type.to_le_bytes());
    buf.extend_from_slice(&0xFFFFu16.to_le_bytes());
    buf.extend_from_slice(&res_id.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0x0030u16.to_le_bytes());
    buf.extend_from_slice(&lang_id.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(data);
    while !buf.len().is_multiple_of(4) {
        buf.push(0);
    }
}

fn push_utf16_z(out: &mut Vec<u8>, text: &str) {
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out.extend_from_slice(&0u16.to_le_bytes());
}

fn align4(out: &mut Vec<u8>) {
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

fn build_version_struct(
    key: &str,
    value_words: bool,
    value: &[u8],
    children: &[Vec<u8>],
) -> Vec<u8> {
    let mut block = Vec::new();
    block.extend_from_slice(&0u16.to_le_bytes());
    let val_len = if value_words {
        (value.len() / 2) as u16
    } else {
        value.len() as u16
    };
    block.extend_from_slice(&val_len.to_le_bytes());
    let w_type = if value_words { 1u16 } else { 0u16 };
    block.extend_from_slice(&w_type.to_le_bytes());
    push_utf16_z(&mut block, key);
    align4(&mut block);
    if !value.is_empty() {
        block.extend_from_slice(value);
        align4(&mut block);
    }
    for child in children {
        align4(&mut block);
        block.extend_from_slice(child);
    }
    let total_len = block.len() as u16;
    block[0..2].copy_from_slice(&total_len.to_le_bytes());
    block
}

fn build_string_entry(key: &str, val: &str) -> Vec<u8> {
    let mut val_bytes = Vec::new();
    push_utf16_z(&mut val_bytes, val);
    build_version_struct(key, true, &val_bytes, &[])
}

fn build_version_info_bytes() -> Vec<u8> {
    let mut fixed = Vec::with_capacity(52);
    fixed.extend_from_slice(&0xFEEF_04BDu32.to_le_bytes());
    fixed.extend_from_slice(&0x0001_0000u32.to_le_bytes());
    fixed.extend_from_slice(&0x0002_0000u32.to_le_bytes());
    fixed.extend_from_slice(&0x0000_0000u32.to_le_bytes());
    fixed.extend_from_slice(&0x0002_0000u32.to_le_bytes());
    fixed.extend_from_slice(&0x0000_0000u32.to_le_bytes());
    fixed.extend_from_slice(&0x0000_003Fu32.to_le_bytes());
    fixed.extend_from_slice(&0x0000_0000u32.to_le_bytes());
    fixed.extend_from_slice(&0x0004_0004u32.to_le_bytes());
    fixed.extend_from_slice(&0x0000_0001u32.to_le_bytes());
    fixed.extend_from_slice(&0x0000_0000u32.to_le_bytes());
    fixed.extend_from_slice(&0x0000_0000u32.to_le_bytes());
    fixed.extend_from_slice(&0x0000_0000u32.to_le_bytes());

    let strings = vec![
        build_string_entry("CompanyName", "namt72424-rgb"),
        build_string_entry("FileDescription", "Vietnamese for Window"),
        build_string_entry("FileVersion", "2.0.0"),
        build_string_entry("InternalName", "VietnameseForWindow"),
        build_string_entry(
            "LegalCopyright",
            "MIT License - Copyright (c) 2026 namt72424-rgb",
        ),
        build_string_entry("OriginalFilename", "VietnameseForWindow.exe"),
        build_string_entry("ProductName", "Vietnamese for Window"),
        build_string_entry("ProductVersion", "2.0.0"),
    ];
    let string_table = build_version_struct("040904B0", true, &[], &strings);
    let string_file_info = build_version_struct("StringFileInfo", true, &[], &[string_table]);

    let mut trans_val = Vec::with_capacity(4);
    trans_val.extend_from_slice(&0x0409u16.to_le_bytes());
    trans_val.extend_from_slice(&0x04B0u16.to_le_bytes());
    let var_entry = build_version_struct("Translation", false, &trans_val, &[]);
    let var_file_info = build_version_struct("VarFileInfo", true, &[], &[var_entry]);

    build_version_struct(
        "VS_VERSION_INFO",
        false,
        &fixed,
        &[string_file_info, var_file_info],
    )
}

fn build_manifest_xml() -> Vec<u8> {
    let xml = concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
        "<assembly xmlns=\"urn:schemas-microsoft-com:asm.v1\" manifestVersion=\"1.0\">",
        "<assemblyIdentity type=\"win32\" name=\"namt72424-rgb.VietnameseForWindow\" version=\"2.0.0.0\" processorArchitecture=\"*\"/>",
        "<dependency><dependentAssembly>",
        "<assemblyIdentity type=\"win32\" name=\"Microsoft.Windows.Common-Controls\" version=\"6.0.0.0\" processorArchitecture=\"*\" publicKeyToken=\"6595b64144ccf1df\" language=\"*\"/>",
        "</dependentAssembly></dependency>",
        "<trustInfo xmlns=\"urn:schemas-microsoft-com:asm.v3\"><security><requestedPrivileges>",
        "<requestedExecutionLevel level=\"asInvoker\" uiAccess=\"false\"/>",
        "</requestedPrivileges></security></trustInfo>",
        "<application xmlns=\"urn:schemas-microsoft-com:asm.v3\"><windowsSettings>",
        "<dpiAware xmlns=\"http://schemas.microsoft.com/SMI/2005/WindowsSettings\">true/pm</dpiAware>",
        "<dpiAwareness xmlns=\"http://schemas.microsoft.com/SMI/2016/WindowsSettings\">PerMonitorV2, PerMonitor</dpiAwareness>",
        "</windowsSettings></application>",
        "<compatibility xmlns=\"urn:schemas-microsoft-com:compatibility.v1\"><application>",
        "<supportedOS Id=\"{e2011457-1546-43c5-a5fe-008deee3d3f0}\"/>",
        "<supportedOS Id=\"{35138b9a-5d96-4fbd-8e2d-a2440225f93a}\"/>",
        "<supportedOS Id=\"{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}\"/>",
        "<supportedOS Id=\"{1f676c76-80e1-4239-95bb-83d0f6d0da78}\"/>",
        "<supportedOS Id=\"{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}\"/>",
        "</application></compatibility>",
        "</assembly>"
    );
    xml.as_bytes().to_vec()
}

fn build_win32_res(payloads: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut res = Vec::new();
    res.extend_from_slice(&0u32.to_le_bytes());
    res.extend_from_slice(&32u32.to_le_bytes());
    res.extend_from_slice(&0xFFFFu16.to_le_bytes());
    res.extend_from_slice(&0u16.to_le_bytes());
    res.extend_from_slice(&0xFFFFu16.to_le_bytes());
    res.extend_from_slice(&0u16.to_le_bytes());
    res.extend_from_slice(&[0u8; 16]);

    for (idx, (_, data)) in payloads.iter().enumerate() {
        append_res_record(&mut res, 3, (idx + 1) as u16, 0x0409, data);
    }

    let mut grp = Vec::with_capacity(6 + payloads.len() * 14);
    grp.extend_from_slice(&0u16.to_le_bytes());
    grp.extend_from_slice(&1u16.to_le_bytes());
    grp.extend_from_slice(&(payloads.len() as u16).to_le_bytes());
    for (idx, (size, data)) in payloads.iter().enumerate() {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        grp.push(dim);
        grp.push(dim);
        grp.push(0);
        grp.push(0);
        grp.extend_from_slice(&1u16.to_le_bytes());
        grp.extend_from_slice(&32u16.to_le_bytes());
        grp.extend_from_slice(&(data.len() as u32).to_le_bytes());
        grp.extend_from_slice(&((idx + 1) as u16).to_le_bytes());
    }
    append_res_record(&mut res, 14, 1, 0x0409, &grp);

    let version_bytes = build_version_info_bytes();
    append_res_record(&mut res, 16, 1, 0x0409, &version_bytes);

    let manifest_bytes = build_manifest_xml();
    append_res_record(&mut res, 24, 1, 0x0409, &manifest_bytes);

    res
}
