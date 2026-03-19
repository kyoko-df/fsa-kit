use colored::*;

const BANNER: &str = r#"
███████╗███████╗ █████╗       ██╗  ██╗██╗████████╗
██╔════╝██╔════╝██╔══██╗      ██║ ██╔╝██║╚══██╔══╝
█████╗  ███████╗███████║█████╗█████╔╝ ██║   ██║
██╔══╝  ╚════██║██╔══██║╚════╝██╔═██╗ ██║   ██║
██║     ███████║██║  ██║      ██║  ██╗██║   ██║
╚═╝     ╚══════╝╚═╝  ╚═╝      ╚═╝  ╚═╝╚═╝   ╚═╝
"#;

const TAGLINE: &str = "Full-Stack Architecture - Modern Development Toolkit";

pub fn show_banner() {
    let colors = [
        Color::BrightBlue,
        Color::Blue,
        Color::Cyan,
        Color::BrightCyan,
        Color::White,
        Color::BrightWhite,
    ];

    let lines: Vec<&str> = BANNER.trim().lines().collect();

    for (i, line) in lines.iter().enumerate() {
        let color = colors[i % colors.len()];
        println!("{}", line.color(color));
    }

    println!("{}", TAGLINE.bright_yellow().italic());
    println!();
}
