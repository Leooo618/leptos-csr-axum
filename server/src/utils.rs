use chrono::TimeZone;

pub fn get_current_timestamp() -> i64 {
    chrono::Utc::now().timestamp()
}

pub fn format_timestamp(value: i64) -> String {
    let dt = chrono::Utc.timestamp_opt(value, 0).unwrap();
    let local = dt.with_timezone(&chrono::Local);
    local.format("%Y-%m-%d %H:%M:%S").to_string()
}