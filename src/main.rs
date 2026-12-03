use frequence::{analytic_gap, probe, Orientation, AXIAL, LATERAL, SCALE};
use std::process::ExitCode;

fn duel() {
    let a = probe(Orientation::Lower, 256).expect("positive resolution");
    let b = probe(Orientation::Upper, 256).expect("positive resolution");
    println!("DISCRIMINATION  fixed readout  switched readout");
    println!("lower model     {:.9}      {:.9}", a.fixed, a.switched);
    println!("upper model     {:.9}      {:.9}", b.fixed, b.switched);
    println!("analytic switched gap: {:.9}", analytic_gap());
}

fn guard() {
    println!("RECONFIGURATION  certified inward margin");
    for (name, check) in [("axial", AXIAL), ("lateral", LATERAL)] {
        let margin = check.margin_micro().expect("valid geometry");
        let decision = if margin >= 0 {
            "passes this guard"
        } else {
            "fails this guard"
        };
        println!("{name:15} {:+.6}  {decision}", margin as f64 / SCALE as f64);
    }
}

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        None | Some("demo") => {
            duel();
            println!();
            guard();
        }
        Some("duel") => duel(),
        Some("guard") => guard(),
        Some("--help" | "-h") => println!("Usage: frequence [demo | duel | guard]"),
        _ => {
            eprintln!("Usage: frequence [demo | duel | guard]");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
