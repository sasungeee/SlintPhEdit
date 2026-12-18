use super::*;

fn stroke(tool: i32, a: P) -> Stroke {
    Stroke {
        tool,
        a,
        last: a,
        ink: Rgba([91, 30, 5, 255]),
        size: 1,
        filled: false,
        text: "1".into(),
    }
}

#[test]
fn grim_selection_to_one_pixel_png() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("selection.ppm");
    std::fs::write(&input, b"P6\n2 1\n255\nabcdef").unwrap();
    let original = files::open(&input).unwrap();
    let mut image = original.clone();
    stroke(11, (1, 0))
        .paint(&mut image, &original, (1, 0), true)
        .unwrap();
    assert_eq!(image.dimensions(), (1, 1));
    assert_eq!(image[(0, 0)], Rgba([100, 101, 102, 255]));
    let mut pen = stroke(1, (0, 0));
    let before = image.clone();
    pen.paint(&mut image, &before, (0, 0), true).unwrap();
    let out = dir.path().join("shot.png");
    files::save(&image, &out).unwrap();
    assert_eq!(files::open(&out).unwrap()[(0, 0)], pen.ink);
}

#[test]
fn one_pixel_tools() {
    let source = Pic::from_pixel(1, 1, Rgba([10, 80, 128, 255]));
    for tool in 1..=11 {
        let mut image = source.clone();
        let mut s = stroke(tool, (0, 0));
        s.paint(&mut image, &source, (0, 0), true).unwrap();
        assert_eq!(image.dimensions(), (1, 1));
        if matches!(tool, 1 | 3..=6) {
            assert_eq!(image[(0, 0)], s.ink);
        }
    }
}

#[test]
fn formats_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let image = Pic::from_pixel(4, 3, Rgba([40, 50, 60, 255]));
    for ext in [
        "png", "jpg", "gif", "webp", "bmp", "tiff", "ico", "ppm", "tga", "qoi",
    ] {
        let path = dir.path().join(format!("out.{ext}"));
        files::save(&image, &path).unwrap_or_else(|e| panic!("{ext}: {e}"));
        assert_eq!(files::open(&path).unwrap().dimensions(), (4, 3));
    }
}

#[test]
fn failed_export_keeps_existing_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old.ico");
    std::fs::write(&path, b"previous").unwrap();
    assert!(files::save(&Pic::new(512, 512), &path).is_err());
    assert_eq!(std::fs::read(path).unwrap(), b"previous");
}

#[test]
#[ignore = "requires libheif tools and encoders"]
fn heif_formats() {
    let dir = tempfile::tempdir().unwrap();
    let image = Pic::from_pixel(64, 64, Rgba([40, 50, 60, 255]));
    for ext in ["avif", "heic", "heif"] {
        let path = dir.path().join(format!("out.{ext}"));
        files::save(&image, &path).unwrap();
        assert_eq!(files::open(&path).unwrap().dimensions(), (64, 64));
    }
}
