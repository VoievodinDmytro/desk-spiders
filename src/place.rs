// Where the settings and the memory live: beside the program, as ever; in %LOCALAPPDATA%\desk-spiders when nothing can be written there (Program Files, a stick that is locked). What lies beside the program is never moved and never deleted.
use std::{
    fs::OpenOptions,
    io::ErrorKind,
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};
/// can a new file be made beside `f`, and, if `f` is there, may it be written
fn writable(f: &Path) -> bool {
    let Some(dir) = f.parent() else { return false };
    let probe = dir.join(format!("spiders-probe-{}.tmp", std::process::id()));
    // FILE_FLAG_DELETE_ON_CLOSE: the probe goes away by itself, also after a crash
    if OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .custom_flags(0x0400_0000)
        .open(probe)
        .is_err()
    {
        return false;
    }
    // only a refusal counts: a file that somebody holds for a moment is still ours
    !matches!(OpenOptions::new().append(true).open(f), Err(e) if e.kind() == ErrorKind::PermissionDenied)
}
/// the file to write, for the one that would lie beside the program; `local`: %LOCALAPPDATA%
pub fn choose(beside: &Path, local: Option<PathBuf>) -> PathBuf {
    if writable(beside) {
        return beside.to_path_buf();
    }
    let other = local
        .filter(|l| l.is_absolute())
        .map(|l| l.join("desk-spiders"))
        .filter(|d| std::fs::create_dir_all(d).is_ok());
    match (other, beside.file_name()) {
        (Some(d), Some(n)) => d.join(n),
        _ => beside.to_path_buf(),
    }
}
/// the file to read in the place of `f`: what was written here before, else what came beside the program
pub fn read_from(f: PathBuf, beside: &Path) -> PathBuf {
    if f.exists() {
        return f;
    }
    match (beside.parent(), f.file_name()) {
        (Some(d), Some(n)) => d.join(n),
        _ => f,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn room(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("spiders-place-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    #[test]
    fn a_folder_that_takes_files_is_used_as_before() {
        let (d, l) = (room("open"), room("open-local"));
        let f = d.join("spiders.txt");
        assert_eq!(choose(&f, Some(l.clone())), f);
        std::fs::write(&f, "1").unwrap();
        assert_eq!(choose(&f, Some(l.clone())), f);
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "1");
        assert_eq!(
            std::fs::read_dir(&d).unwrap().count(),
            1,
            "the probe is gone"
        );
        assert!(!l.join("desk-spiders").exists());
    }
    #[test]
    fn with_nowhere_to_write_beside_it_is_the_local_folder() {
        let l = room("local");
        let f = room("gone").join("no such folder").join("spiders.txt");
        assert_eq!(
            choose(&f, Some(l.clone())),
            l.join("desk-spiders").join("spiders.txt")
        );
        // without %LOCALAPPDATA% nothing changes
        assert_eq!(choose(&f, None), f);
        assert_eq!(choose(&f, Some("relative".into())), f);
    }
    #[test]
    fn a_file_that_may_not_be_written_is_read_and_left_alone() {
        let (d, l) = (room("locked"), room("locked-local"));
        let f = d.join("spiders.txt");
        std::fs::write(&f, "old").unwrap();
        let mut p = std::fs::metadata(&f).unwrap().permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&f, p.clone()).unwrap();
        let to = choose(&f, Some(l.clone()));
        assert_eq!(to, l.join("desk-spiders").join("spiders.txt"));
        assert_eq!(
            read_from(to.clone(), &f),
            f,
            "nothing written yet: the old one is read"
        );
        std::fs::write(&to, "new").unwrap();
        assert_eq!(read_from(to.clone(), &f), to);
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "old");
        p.set_readonly(false);
        std::fs::set_permissions(&f, p).unwrap();
    }
}
