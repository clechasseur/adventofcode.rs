use std::env;
use std::sync::Mutex;
use std::thread::sleep;
use std::time::{Duration, Instant};

const MS_BETWEEN_REQUESTS_ENV_VAR: &str = "AOCLP_MS_BETWEEN_REQUESTS";
const DEFAULT_SLEEP_TIME: Duration = Duration::from_secs(60);

fn sleep_time() -> Duration {
    match env::var(MS_BETWEEN_REQUESTS_ENV_VAR) {
        Ok(ms_between_requests) => Duration::from_millis(ms_between_requests.parse().unwrap()),
        Err(_) => DEFAULT_SLEEP_TIME,
    }
}

#[derive(Debug, Copy, Clone)]
struct ThrottlingInfo {
    next_request: Instant,
    sleep_time: Duration,
}

pub fn throttle() {
    static THROTTLING_INFO: Mutex<Option<ThrottlingInfo>> = Mutex::new(None);

    let mut info_guard = THROTTLING_INFO.lock().unwrap();
    let now = Instant::now();
    let info = info_guard
        .unwrap_or_else(|| ThrottlingInfo { next_request: now, sleep_time: sleep_time() });

    if info.next_request > now {
        sleep(info.next_request.duration_since(now));
    }

    *info_guard = Some(ThrottlingInfo { next_request: now + info.sleep_time, ..info });
}
