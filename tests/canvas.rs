use raytracer::canvas::Canvas;
use raytracer::color::Color;

#[test]
fn test_ppm_header() {
    let canvas = Canvas::new(5, 3);
    let ppm = canvas.to_ppm();
    let lines: Vec<&str> = ppm.lines().collect();
    assert_eq!(lines[0], "P3");
    assert_eq!(lines[1], "5 3");
    assert_eq!(lines[2], "255");
}

#[test]
fn test_ppm_pixel_data() {
    let mut canvas = Canvas::new(5, 3);
    let c1 = Color::new(1.0, 0.0, 0.0);
    let c2 = Color::new(0.0, 0.5, 0.0);
    let c3 = Color::new(0.0, 0.0, 1.0);
    canvas.write_pixel(0, 0, c1);
    canvas.write_pixel(2, 1, c2);
    canvas.write_pixel(4, 2, c3);
    let ppm = canvas.to_ppm();
    let lines: Vec<&str> = ppm.lines().collect();
    assert_eq!(lines[3], "255 0 0 0 0 0 0 0 0 0 0 0 0 0 0");
    assert_eq!(lines[4], "0 0 0 0 0 0 0 128 0 0 0 0 0 0 0");
    assert_eq!(lines[5], "0 0 0 0 0 0 0 0 0 0 0 0 0 0 255");
}

#[test]
fn test_ppm_pixel_data_is_clamped() {
    let mut canvas = Canvas::new(5, 3);
    canvas.write_pixel(0, 0, Color::new(1.5, 0.0, 0.0));
    canvas.write_pixel(2, 1, Color::new(0.0, 0.5, 0.0));
    canvas.write_pixel(4, 2, Color::new(-0.5, 0.0, 1.0));
    let ppm = canvas.to_ppm();
    let lines: Vec<&str> = ppm.lines().collect();
    assert_eq!(lines[3], "255 0 0 0 0 0 0 0 0 0 0 0 0 0 0");
    assert_eq!(lines[4], "0 0 0 0 0 0 0 128 0 0 0 0 0 0 0");
    assert_eq!(lines[5], "0 0 0 0 0 0 0 0 0 0 0 0 0 0 255");
}

#[test]
fn test_ppm_line_wrap() {
    let mut canvas = Canvas::new(10, 2);
    let color = Color::new(1.0, 0.8, 0.6);
    for y in 0..canvas.height {
        for x in 0..canvas.width {
            canvas.write_pixel(x, y, color);
        }
    }
    let ppm = canvas.to_ppm();
    let lines: Vec<&str> = ppm.lines().collect();

    assert_eq!(
        lines[3],
        "255 204 153 255 204 153 255 204 153 255 204 153 255 204 153 255 204"
    );
    assert_eq!(
        lines[4],
        "153 255 204 153 255 204 153 255 204 153 255 204 153"
    );
    assert_eq!(
        lines[5],
        "255 204 153 255 204 153 255 204 153 255 204 153 255 204 153 255 204"
    );
    assert_eq!(
        lines[6],
        "153 255 204 153 255 204 153 255 204 153 255 204 153"
    );
}

#[test]
fn test_binary_ppm_header_and_clamped_pixels() {
    let mut canvas = Canvas::new(2, 1);
    canvas.write_pixel(0, 0, Color::new(1.5, 0.0, 0.5));
    canvas.write_pixel(1, 0, Color::new(-0.5, 0.2, 1.0));
    let mut out = Vec::new();
    canvas.write_ppm_binary(&mut out).unwrap();
    let header = b"P6\n2 1\n255\n";
    assert_eq!(&out[..header.len()], header);
    assert_eq!(&out[header.len()..], &[255, 0, 128, 0, 51, 255]);
}
