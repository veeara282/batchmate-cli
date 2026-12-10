use anyhow::{Result, anyhow};
use chrono::{DateTime, Local, Utc};
use icalendar::{Calendar, Component, DatePerhapsTime, EventLike};

#[derive(Clone, Debug)]
pub struct RCEvent {
    pub summary: String,
    // Not used yet; reserved for upcoming commands.
    #[allow(dead_code)]
    pub description: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub location: String,
    pub zoom_url: String,
}

fn convert_ical_time(raw: DatePerhapsTime) -> Result<DateTime<Utc>> {
    match raw {
        DatePerhapsTime::Date(_dt) => Err(anyhow!("Full day event unsupported for now")),
        DatePerhapsTime::DateTime(dtm) => dtm
            .as_dt_with_tz()
            .map(|dt| dt.with_timezone(&Utc))
            .ok_or(anyhow!("Datetime conversion failed")),
    }
}

fn simplify_location(raw: &str) -> String {
    raw.split("-").next().unwrap_or_default().trim().to_string()
}

/// Lists ongoing and future events, soonest first.
///
/// With `today_only`, events are limited to those starting before the end of
/// the current local day (events already in progress are included).
pub fn list_upcoming_events(calendar: Calendar, limit: usize, today_only: bool) -> Vec<RCEvent> {
    let end_of_today = Local::now()
        .date_naive()
        .succ_opt()
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .and_then(|d| d.and_local_timezone(Local).earliest())
        .map(|d| d.with_timezone(&Utc));
    let mut events_list = calendar
        .events()
        .filter(|event| {
            event.get_summary().is_some()
                && event.get_start().is_some()
                && event.get_end().is_some()
        })
        .map(|event| {
            let start_raw = event.get_start().unwrap();
            let end_raw = event.get_end().unwrap();
            RCEvent {
                summary: event.get_summary().unwrap_or_default().to_string(),
                description: event.get_description().unwrap_or_default().to_string(),
                start_time: convert_ical_time(start_raw).unwrap(),
                end_time: convert_ical_time(end_raw).unwrap(),
                location: simplify_location(event.get_location().unwrap_or_default()),
                zoom_url: event
                    .property_value("X-CONFERENCE-URL")
                    .unwrap_or_default()
                    .to_string(),
            }
        })
        .filter(|event| event.end_time >= Utc::now())
        .filter(|event| match (today_only, end_of_today) {
            (true, Some(cutoff)) => event.start_time < cutoff,
            _ => true,
        })
        .collect::<Vec<RCEvent>>();
    events_list.sort_by_key(|event| event.start_time);
    events_list.truncate(limit);
    events_list
}
