#![forbid(unsafe_code)]
use sigmaos_helpdesk::*;

fn main() {
    let (backend, tools, notes) = live();
    println!("crash backend: {backend:?}");
    let found: Vec<_> = tools.iter().filter(|t| t.path.is_some()).collect();
    println!("support tools found: {}/{}", found.len(), tools.len());
    for t in &found {
        println!("  {} -> {}", t.name, t.path.as_deref().unwrap());
    }
    for n in notes {
        println!("note: {n}");
    }
}
