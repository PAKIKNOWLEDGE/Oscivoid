use chrono::Local;

pub struct ClockState {
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub date_str: String,
    pub day_progress: f64,
    pub year_progress: f64,
    pub colon_visible: bool,
}

impl ClockState {
    pub fn now() -> Self {
        let now = Local::now();
        let h = now.format("%H").to_string().parse().unwrap_or(0);
        let m = now.format("%M").to_string().parse().unwrap_or(0);
        let s = now.format("%S").to_string().parse().unwrap_or(0);

        let day_of_year = now.format("%j").to_string().parse::<f64>().unwrap_or(1.0);
        let days_in_year = if now.format("%Y").to_string().parse::<i32>().unwrap_or(2026) % 4 == 0 {
            366.0
        } else {
            365.0
        };

        let seconds_today = h as f64 * 3600.0 + m as f64 * 60.0 + s as f64;

        ClockState {
            hour: h,
            minute: m,
            second: s,
            date_str: now.format("%A, %B %d, %Y").to_string(),
            day_progress: seconds_today / 86400.0,
            year_progress: day_of_year / days_in_year,
            colon_visible: s % 2 == 0,
        }
    }
}
