// A small ISO9660 NoCloud seed writer keeps runtime setup free of Python/mkisofs.
use anyhow::{Result, ensure};
const SECTOR: usize = 2048;
fn both32(b: &mut [u8], offset: usize, n: u32) {
    b[offset..offset + 4].copy_from_slice(&n.to_le_bytes());
    b[offset + 4..offset + 8].copy_from_slice(&n.to_be_bytes());
}
fn both16(b: &mut [u8], offset: usize, n: u16) {
    b[offset..offset + 2].copy_from_slice(&n.to_le_bytes());
    b[offset + 2..offset + 4].copy_from_slice(&n.to_be_bytes());
}
fn record(extent: u32, size: u32, name: &[u8], directory: bool) -> Vec<u8> {
    let len = 33 + name.len() + usize::from(name.len().is_multiple_of(2));
    let mut r = vec![0; len];
    r[0] = len as u8;
    both32(&mut r, 2, extent);
    both32(&mut r, 10, size);
    r[18..25].copy_from_slice(&[126, 1, 1, 0, 0, 0, 0]);
    r[25] = if directory { 2 } else { 0 };
    both16(&mut r, 28, 1);
    r[32] = name.len() as u8;
    r[33..33 + name.len()].copy_from_slice(name);
    r
}
pub fn write(path: &std::path::Path, user_data: &str, metadata: &str) -> Result<()> {
    let files = [
        ("user-data", user_data.as_bytes()),
        ("meta-data", metadata.as_bytes()),
    ];
    let mut next = 21;
    let mut entries = Vec::new();
    for (name, data) in files {
        entries.push((name, data, next));
        next += data.len().div_ceil(SECTOR).max(1);
    }
    let mut iso = vec![0u8; next * SECTOR];
    {
        let p = &mut iso[16 * SECTOR..17 * SECTOR];
        p[0] = 1;
        p[1..6].copy_from_slice(b"CD001");
        p[6] = 1;
        p[8..40].fill(b' ');
        p[40..72].fill(b' ');
        p[40..46].copy_from_slice(b"cidata");
        both32(p, 80, next as u32);
        both16(p, 120, 1);
        both16(p, 124, 1);
        both16(p, 128, SECTOR as u16);
        both32(p, 132, 10);
        p[140..144].copy_from_slice(&18u32.to_le_bytes());
        p[148..152].copy_from_slice(&19u32.to_be_bytes());
        let root = record(20, SECTOR as u32, &[0], true);
        p[156..190].copy_from_slice(&root);
        p[881] = 1;
    }
    {
        let p = &mut iso[17 * SECTOR..18 * SECTOR];
        p[0] = 255;
        p[1..6].copy_from_slice(b"CD001");
        p[6] = 1;
    }
    for (sector, big) in [(18, false), (19, true)] {
        let p = &mut iso[sector * SECTOR..(sector + 1) * SECTOR];
        p[0] = 1;
        p[2..6].copy_from_slice(&if big {
            20u32.to_be_bytes()
        } else {
            20u32.to_le_bytes()
        });
        p[6..8].copy_from_slice(&if big {
            1u16.to_be_bytes()
        } else {
            1u16.to_le_bytes()
        });
    }
    let mut directory = Vec::new();
    directory.extend(record(20, SECTOR as u32, &[0], true));
    directory.extend(record(20, SECTOR as u32, &[1], true));
    for (name, data, extent) in entries {
        directory.extend(record(
            extent as u32,
            data.len() as u32,
            name.as_bytes(),
            false,
        ));
        iso[extent * SECTOR..extent * SECTOR + data.len()].copy_from_slice(data);
    }
    ensure!(directory.len() <= SECTOR, "Seed directory overflow");
    iso[20 * SECTOR..20 * SECTOR + directory.len()].copy_from_slice(&directory);
    std::fs::write(path, iso)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seed_contains_valid_volume_and_files() {
        let p = std::env::temp_dir().join(format!("openvm-seed-{}.iso", uuid::Uuid::new_v4()));
        write(&p, "#cloud-config\n", "instance-id: test\n").unwrap();
        let b = std::fs::read(&p).unwrap();
        assert_eq!(&b[16 * SECTOR + 40..16 * SECTOR + 46], b"cidata");
        assert!(b.windows(9).any(|w| w == b"user-data"));
        std::fs::remove_file(p).unwrap();
    }
}
