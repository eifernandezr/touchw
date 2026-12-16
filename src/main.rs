use std::env;
use std::fs::{FileTimes, OpenOptions};
use std::io;
use std::path::Path;
use std::time::SystemTime;

// I hate New-Item

fn main() {
    let now = SystemTime::now();
    for path in env::args().skip(1) {
        let _ = touch_file(&path, now);
    }
}

fn touch_file<P: AsRef<Path>>(path: P, time: SystemTime) -> io::Result<()> {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .open(path)?;
    file.set_times(FileTimes::new()
        .set_accessed(time)
        .set_modified(time)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::Duration;

    #[test]
    fn test_touch_new_file() {
        let path = env::temp_dir().join("touchw_test_create.txt");
        let _ = fs::remove_file(&path);
        touch_file(&path, SystemTime::now()).unwrap();
        assert!(path.exists());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_updates_existing_timestamp() {
        let path = env::temp_dir().join("touchw_test_update.txt");
        fs::write(&path, "keep my contents").unwrap();
        let past = SystemTime::now() - Duration::from_secs(3600);
        touch_file(&path, past).unwrap();
        let modified = fs::metadata(&path).unwrap().modified().unwrap();
        assert!(SystemTime::now().duration_since(modified).unwrap() >= Duration::from_secs(3600));
        assert_eq!(fs::read_to_string(&path).unwrap(), "keep my contents");
        let _ = fs::remove_file(&path);
    }
}
