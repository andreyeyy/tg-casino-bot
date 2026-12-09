use std::time::{SystemTime, UNIX_EPOCH};

pub fn unixtime() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before the Unix epoch")
        .as_secs()
}

pub fn display_time(seconds: u64) -> String {
    if seconds < 60 {
        format!("{seconds} сек")
    }
    else if seconds < 3600 {
        let min = seconds / 60;
        format!("{min} мин")
    }
    else {
        let hours = seconds / 3600;
        let last_two = hours % 100;
        let last = hours % 10;

        if hours == 1 {
            format!("{hours} час")
        } else if (11..=14).contains(&last_two) {
            format!("{hours} часов")
        } else {
            match last {
                2..=4 => format!("{hours} часа"),
                _ => format!("{hours} часов"),
            }
        }
    }
}
