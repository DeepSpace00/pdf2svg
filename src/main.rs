use hayro_svg::hayro_interpret::InterpreterSettings;
use hayro_svg::hayro_syntax::Pdf;
use hayro_svg::{RenderCache, SvgRenderSettings, convert};
use std::{env, error::Error, fs, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pdf2svg: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let (Some(input), Some(output)) = (args.next(), args.next()) else {
        return Err("usage: pdf2svg <in.pdf> <out.svg> [<page>|all]".into());
    };
    let page = args.next().map_or("1".into(), |s| s.to_string_lossy().into_owned());
    let output = output.to_string_lossy();
    let all = page == "all";

    let pdf = Pdf::new(fs::read(input)?).map_err(|e| format!("can't parse PDF: {e:?}"))?;
    let pages = pdf.pages();

    let range = if all {
        if !output.contains("%d") {
            return Err("output name must contain %d when using 'all'".into());
        }
        0..pages.len()
    } else {
        let n: usize = page.parse()?;
        if !(1..=pages.len()).contains(&n) {
            return Err(format!("page {n} out of range (1-{})", pages.len()).into());
        }
        n - 1..n
    };

    let (cache, interp, render) = (RenderCache::new(), InterpreterSettings::default(), SvgRenderSettings::default());
    for i in range {
        let name = if all { output.replacen("%d", &(i + 1).to_string(), 1) } else { output.to_string() };
        fs::write(name, convert(&pages[i], &cache, &interp, &render))?;
    }
    Ok(())
}