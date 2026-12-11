//! Draws a chain into a wgpu texture on a device this example made, copies the texture back and writes a PNG:
//! `cargo run --example texture --features gpu [chain] [out.png]`. A host that draws with wgpu skips the copy and
//! samples the texture.

#[cfg(feature = "gpu")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use pixshade::{Chain, ShaderPalette, gpu::Gpu};

    let mut args = std::env::args().skip(1);
    let chain = Chain::parse(
        &args
            .next()
            .unwrap_or_else(|| "neon_grid|crt|vignette".into()),
    )?;
    let out = args.next().unwrap_or_else(|| "pixshade.png".into());
    let (w, h) = (640u32, 360u32);

    // the host's device: here made by the example
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))?;
    let name = adapter.get_info().name;
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))?;

    let mut gpu = Gpu::with_device(device.clone(), queue.clone(), name);
    let texture = gpu
        .draw(&chain, w, h, 1.5, 1.0, &ShaderPalette::cyberpunk())
        .clone();

    // copy to a buffer (rows padded to 256 bytes) and map it
    let row = (w * 4).next_multiple_of(256);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * h),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([enc.finish()]);
    buffer
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("a mapped buffer"));
    device.poll(wgpu::PollType::wait_indefinitely())?;
    let data = buffer.slice(..).get_mapped_range()?;
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h as usize {
        rgba.extend_from_slice(&data[y * row as usize..][..(w * 4) as usize]);
    }
    std::fs::write(&out, png(w, h, &rgba))?;
    println!("{} -> {out}", chain.text());
    Ok(())
}

#[cfg(not(feature = "gpu"))]
fn main() {
    eprintln!("run with --features gpu");
}

/// An RGBA PNG with stored (uncompressed) deflate blocks: no dependency for an example.
#[cfg(feature = "gpu")]
fn png(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    fn crc(bytes: &[u8]) -> u32 {
        let mut c = !0u32;
        for &b in bytes {
            c ^= u32::from(b);
            for _ in 0..8 {
                c = if c & 1 != 0 {
                    0xEDB8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
            }
        }
        !c
    }
    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
        out.extend((body.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend(kind);
        out.extend(body);
        let sum = crc(&out[start..]);
        out.extend(sum.to_be_bytes());
    }
    let mut raw = Vec::with_capacity(rgba.len() + h as usize);
    for line in rgba.chunks((w * 4) as usize) {
        raw.push(0);
        raw.extend(line);
    }
    let mut z = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, b) in blocks.iter().enumerate() {
        z.push(u8::from(i + 1 == blocks.len()));
        z.extend((b.len() as u16).to_le_bytes());
        z.extend((!(b.len() as u16)).to_le_bytes());
        z.extend(*b);
    }
    let (mut a, mut s) = (1u32, 0u32);
    for &b in &raw {
        a = (a + u32::from(b)) % 65521;
        s = (s + a) % 65521;
    }
    z.extend(((s << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut head = Vec::new();
    head.extend(w.to_be_bytes());
    head.extend(h.to_be_bytes());
    head.extend([8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &head);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}
