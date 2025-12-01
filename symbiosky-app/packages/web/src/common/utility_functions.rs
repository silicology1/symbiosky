pub fn ts_to_datetime(ts: i64) -> String {
    use chrono::DateTime;

    if ts <= 0 {
        return "Not Set".into();
    }

    let ndt = DateTime::from_timestamp_secs(ts);
    if let Some(dt) = ndt {
        return dt.to_rfc2822().to_string();
    }

    "Invalid Timestamp".into()
}

pub fn format_sysky(amount: u64) -> String {
    let decimals = 9;
    let factor = 10u64.pow(decimals);
    let whole = amount / factor;
    let fractional = amount % factor;

    if fractional == 0 {
        format!("{whole} SYSKY")
    } else {
        format!(
            "{}.{} SYSKY",
            whole,
            format!("{:0width$}", fractional, width = decimals as usize).trim_end_matches('0')
        )
    }
}
