use ftcs_rust::Field;
use std::fmt::Write;

const N: usize = 61;
const R: f64 = 0.2;

fn color(t: f64) -> String {
    let ramp = [
        [13., 27., 53.],
        [26., 92., 142.],
        [27., 182., 175.],
        [169., 227., 145.],
        [255., 218., 98.],
    ];
    let v = t.clamp(0., 1.) * 4.;
    let i = (v as usize).min(3);
    let channel =
        |j: usize| (ramp[i][j] + (ramp[i + 1][j] - ramp[i][j]) * (v - i as f64)).round() as u8;
    format!("#{:02x}{:02x}{:02x}", channel(0), channel(1), channel(2))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut field = Field::new(N, R, |x, y| {
        (-40. * ((x - 0.5).powi(2) + (y - 0.5).powi(2))).exp()
    })?;
    let mut csv = String::from("step,center,maximum\n");
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="1020" height="466" viewBox="0 0 1020 466">
<title>Difusão de um pico central em três instantes</title>
<rect width="1020" height="466" rx="16" fill="#071326"/>
<g font-family="Arial,sans-serif" fill="#eef6ff">
<text x="28" y="39" font-size="24" font-weight="bold">Difusão 2D</text>
<text x="992" y="38" font-size="16" text-anchor="end" fill="#8fbbd1">FTCS   /   61 × 61   /   r = 0,20</text>"##,
    );
    let mut panel = 0;
    for step in 0..=400 {
        let u = field.values();
        let peak = u.iter().copied().fold(0., f64::max);
        writeln!(csv, "{step},{:.10},{peak:.10}", u[N * N / 2])?;
        if [0, 100, 400].contains(&step) {
            let x = 28 + panel * 329;
            let mut paths = vec![String::new(); 101];
            for (i, value) in u.iter().enumerate() {
                let bin = (value.clamp(0., 1.) * 100.).round() as usize;
                write!(paths[bin], "M{} {}h5v5h-5Z", i % N * 5, i / N * 5)?;
            }
            writeln!(
                svg,
                r#"<g transform="translate({x} 62)" shape-rendering="crispEdges">"#
            )?;
            for (bin, path) in paths.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
                writeln!(
                    svg,
                    r#"<path fill="{}" d="{path}"/>"#,
                    color(bin as f64 / 100.)
                )?;
            }
            writeln!(
                svg,
                r#"</g><text x="{x}" y="396" font-size="17">Passo {step}   ·   Pico {peak:.3}</text>"#
            )?;
            println!("Passo {step:3} | pico {peak:.6}");
            panel += 1;
        }
        if step < 400 {
            field.step();
        }
    }
    for i in 0..=100 {
        writeln!(
            svg,
            r#"<rect x="{}" y="427" width="9" height="10" fill="{}"/>"#,
            55 + i * 9,
            color(i as f64 / 100.)
        )?;
    }
    svg.push_str(r#"<text x="28" y="438">0</text><text x="982" y="438">1</text></g></svg>"#);
    std::fs::write("diffusion.svg", svg)?;
    std::fs::write("profile.csv", csv)?;
    Ok(())
}
