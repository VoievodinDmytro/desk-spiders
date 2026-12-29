// Spiders made of characters. Without words: over the desktop. --window: a window with ground and light.
// --shot file.bmp desk|widow|thread|window seconds [second,x,y ...]   --test desk|widow|thread|window seconds [mode 0-3]   --trial: what every mode does about a mouse that is not there
#![windows_subsystem = "windows"]
#[cfg_attr(target_os = "macos", allow(dead_code))]
mod audio;
mod beast;
#[cfg(windows)]
mod card;
mod debut;
#[cfg_attr(target_os = "linux", allow(dead_code))]
mod desk;
mod fly;
mod gl;
mod house;
mod housecheck;
mod huntsman;
#[cfg_attr(target_os = "linux", allow(dead_code))]
mod keep;
mod lang;
mod math;
#[cfg_attr(target_os = "linux", allow(dead_code))]
mod menu;
mod mind;
#[cfg_attr(target_os = "linux", allow(dead_code))]
mod mode;
#[cfg_attr(target_os = "linux", allow(dead_code))]
mod naturecheck;
mod panel;
mod pholcheck;
mod pholcus;
#[cfg(windows)]
mod place;
#[cfg(windows)]
mod settings;
#[cfg_attr(target_os = "macos", allow(dead_code))]
mod sound;
#[cfg(any(windows, target_os = "linux"))]
mod soundout;
mod stage;
mod trial;
mod web;
mod widow;
#[cfg(windows)]
mod win;
#[cfg(windows)]
use win as sys;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac as sys;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as sys;
fn kind(s: &str) -> i32 {
    if s.contains("pholcus") {
        7
    } else if s.contains("house") {
        6
    } else if s.contains("hunts") {
        5
    } else if s.contains("jump") {
        4
    } else if s.contains("harvest") {
        3
    } else if s.contains("widow") {
        1
    } else if s.contains("thread") {
        2
    } else {
        0
    }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let w = |i: usize| a.get(i).map(|s| s.as_str()).unwrap_or("");
    std::panic::set_hook(Box::new(|e| sys::say(&format!("{e}"))));
    match w(0) {
        "--house" => housecheck::check(w(1), w(2)),
        "--phol" => pholcheck::check(w(1), w(2)),
        "--nature" => naturecheck::run(w(1), w(2)),
        "--shot"
            if ![
                "tarantula",
                "widow",
                "thread",
                "harvest",
                "jump",
                "hunts",
                "house",
                "pholcus",
                "window",
            ]
            .iter()
            .any(|n| w(2).contains(n)) =>
        {
            sys::say(&format!(
                "--shot: unknown kind '{}': tarantula, widow, thread, harvest, jump, hunts, house, pholcus or window",
                w(2)
            ));
            std::process::exit(2)
        }
        "--shot" => trial::shot(
            w(1),
            w(2) != "window",
            kind(w(2)),
            w(2).trim_start_matches(char::is_alphabetic).parse().ok(),
            w(3).parse().unwrap(),
            &a[4..]
                .iter()
                .map(|s| {
                    let q: Vec<f32> = s.split(',').map(|x| x.parse().unwrap()).collect();
                    (q[0], q[1], q[2])
                })
                .collect::<Vec<_>>(),
        ),
        "--test" => {
            if w(1) != "window" {
                let (secs, who, mode) =
                    (w(2).parse().unwrap(), kind(w(1)), w(3).parse().unwrap_or(0));
                sys::run(move || desk::desk(secs, who, mode))
            } else {
                sys::window(w(2).parse().unwrap())
            }
        }
        "--film" => trial::film(
            kind(w(1)),
            w(2).parse().unwrap(),
            w(3).parse().unwrap(),
            w(4).parse().unwrap(),
            &a[5..],
        ),
        "--fade" => trial::fade(),
        "--scare" => trial::scare(),
        "--call" => trial::call(),
        "--pace" => trial::pace(),
        "--sad" => {
            trial::sad();
            sys::answer()
        }
        "--brains" => trial::brains(),
        "--walk" => trial::walks(kind(w(1)), w(2)),
        "--smooth" => trial::smooths(),
        "--idle" => trial::idles(w(1)),
        "--look" => trial::looks(w(1)),
        "--wash" => trial::washes(w(1)),
        "--habit" => trial::habits(kind(w(1)), w(2)),
        "--web" => trial::weaving(w(1)),
        "--fly" => fly::sheet(w(1)),
        "--strike" => trial::strikes(w(1)),
        "--fright" => trial::frights(),
        "--meal" => trial::meal(),
        "--hunt" => trial::hunt(w(1) == "stats"),
        "--hunter" => trial::hunter(w(1)),
        "--sprint" => trial::sprint_bench(),
        "--sprintshot" => trial::sprint_sheet(w(1)),
        "--run" => trial::runs(w(1)),
        "--promo" => trial::promo(w(1), w(2)),
        "--stop" => trial::stops(w(1)),
        "--sound" => audio::check(w(1)),
        "--stutter" => trial::stutter(w(1)),
        "--edge" => trial::edge::run(w(1), w(2), w(3), w(4)),
        "--switch" => trial::switches(),
        "--snap" => trial::snap(w(1)),
        "--turn" => trial::turns(w(1)),
        "--rimjump" => trial::rimjumps(),
        "--debut" => trial::debut(w(1)),
        "--panel" => trial::panels(w(1), kind(w(2))),
        "--faces" => trial::faces(w(1)),
        #[cfg(target_os = "macos")]
        "--menu" => {
            keep::TRIAL.store(true, std::sync::atomic::Ordering::Relaxed);
            sys::rehearse(5, [5, 7])
        }
        "--trial" => trial::trial(),
        "--window" => sys::window(0.),
        "" => sys::run(|| desk::desk(0., -1, 0)),
        _ => {
            let who = kind(w(0));
            sys::run(move || desk::desk(0., who, 0))
        }
    }
}
