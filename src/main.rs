// Spiders made of characters. Without words: over the desktop. --window: a window with ground and light.
// --shot file.bmp desk|widow|thread|window seconds [second,x,y ...]   --test desk|widow|thread|window seconds [mode 0-3]   --trial: what every mode does about a mouse that is not there
#![windows_subsystem = "windows"]
mod beast; mod gl; mod lang; mod math; mod mind; mod mode; mod stage; mod stay; mod widow; mod win;
fn kind(s: &str) -> i32 { if s.contains("jump") { 4 } else if s.contains("harvest") { 3 } else if s.contains("widow") { 1 } else if s.contains("thread") { 2 } else { 0 } }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let w = |i: usize| a.get(i).map(|s| s.as_str()).unwrap_or("");
    std::panic::set_hook(Box::new(|e| win::say(&format!("{e}"))));
    match w(0) { "--shot" => win::shot(w(1), w(2) != "window", kind(w(2)), w(2).trim_start_matches(char::is_alphabetic).parse().ok(), w(3).parse().unwrap(), &a[4..].iter().map(|s| { let q: Vec<f32> = s.split(',').map(|x| x.parse().unwrap()).collect(); (q[0], q[1], q[2]) }).collect::<Vec<_>>()), "--test" => if w(1) != "window" { win::desk(w(2).parse().unwrap(), kind(w(1)), w(3).parse().unwrap_or(0)) } else { win::window(w(2).parse().unwrap()) }, "--film" => win::film(kind(w(1)), w(2).parse().unwrap(), w(3).parse().unwrap(), w(4).parse().unwrap(), &a[5..]), "--fade" => win::fade(), "--scare" => win::scare(), "--call" => win::call(), "--pace" => win::pace(), "--sad" => win::sad(), "--brains" => win::brains(), "--life" => win::life(), "--menu" => { win::TRIAL.store(true, std::sync::atomic::Ordering::Relaxed); win::rehearse(5, [5, 7], win::state) } "--trial" => win::trial(), "--window" => win::window(0.), "" => win::desk(0., -1, 0), _ => win::desk(0., kind(w(0)), 0) }
}
