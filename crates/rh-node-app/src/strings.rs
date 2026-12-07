//! Every user-visible string of the desktop app. English only for now; keep text out of the views.

pub const APP_NAME: &str = "RunHarvester Node";

// Status: always a title plus a reason, never colour alone.
pub const STATE_SIGNED_OUT: &str = "Signed out";
pub const REASON_SIGNED_OUT: &str = "Sign in to use this computer as your own proxy.";
pub const STATE_OFF: &str = "Not sharing";
pub const REASON_OFF: &str = "Nothing goes through this computer.";
pub const STATE_CONNECTING: &str = "Connecting…";
pub const REASON_CONNECTING: &str = "Opening a secure tunnel to RunHarvester.";
pub const STATE_ONLINE: &str = "Sharing";
pub const REASON_ONLINE_PRIVATE: &str = "Your RunHarvester jobs reach websites through this computer.";
pub const STATE_PAUSED: &str = "Paused";
pub const REASON_PAUSED_BATTERY: &str = "Running on battery power. Resumes when plugged in.";
pub const REASON_PAUSED_METERED: &str = "This connection is metered. Resumes on an unmetered network.";
pub const REASON_PAUSED_SCHEDULE: &str = "Outside your schedule. Resumes when the next window starts.";
pub const REASON_PAUSED_DAILY_LIMIT: &str = "Daily data cap reached. Resumes at midnight.";
pub const REASON_PAUSED_MONTHLY_LIMIT: &str = "Monthly data volume reached. Resumes next month.";
pub const STATE_UNREACHABLE: &str = "Can’t reach RunHarvester";
pub const STATE_REVOKED: &str = "Access revoked";
pub const REASON_REVOKED: &str = "This node was disconnected from your account on runharvester.com.";
pub const STATE_UPDATE_REQUIRED: &str = "Update required";
pub const REASON_UPDATE_REQUIRED: &str = if crate::update_status::STORE_BUILD {
    "This version can no longer connect. Update it in Microsoft Store."
} else {
    "This version can no longer connect. It updates automatically."
};
pub const STATE_REPLACED: &str = "Stopped";
pub const REASON_REPLACED: &str = "This node connected from another place. Turn it on to take it back.";
pub const TRAY_RECONNECTING: &str = "Reconnecting…";

pub fn reason_paused_manual(resume_at: &str) -> String {
    format!("You paused the node. It resumes at {resume_at}.")
}

pub fn reason_unreachable(retry_in_secs: i64, attempt: u32) -> String {
    format!("Check your internet connection. Retrying in {retry_in_secs} s (attempt {attempt}).")
}

pub fn reason_update_installing(version: &str) -> String {
    format!("This version can no longer connect. Installing {version} now.")
}

// Status actions.
pub const ACTION_RESUME_NOW: &str = "Resume now";
pub const ACTION_RETRY_NOW: &str = "Retry now";
pub const ACTION_SIGN_IN_AGAIN: &str = "Sign in again";
pub const ACTION_TURN_ON: &str = "Start sharing";
pub const ACTION_TURN_OFF: &str = "Stop sharing";

// Update banner.
pub const RESTART_NOW: &str = "Restart now";
pub const UPDATE_DOWNLOAD: &str = "Download";

/// Why the macOS app does not update itself; the running version keeps working in both cases.
pub fn update_blocked(block: rh_node_update::InstallBlock) -> &'static str {
    match block {
        rh_node_update::InstallBlock::MoveToApplications => {
            "A new version is ready. Move RunHarvester Node to the Applications folder to update it."
        }
        rh_node_update::InstallBlock::BundleNotWritable => {
            "A new version is ready, but this app can’t replace itself: its folder is not writable.              The current version keeps working. Download the new one from runharvester.com."
        }
    }
}

pub fn update_downloading(version: &str, percent: Option<u8>) -> String {
    match percent {
        Some(percent) => format!("Downloading version {version} · {percent}%"),
        None => format!("Downloading version {version}…"),
    }
}

pub fn update_ready(version: &str) -> String {
    format!("Version {version} is ready. It installs the next time this node is idle.")
}

pub fn update_installing(version: &str) -> String {
    format!("Installing version {version}…")
}

pub fn update_failed(reason: &str) -> String {
    format!("Update failed — retrying later. {reason}")
}

// Left pane.
pub const ACCOUNT_UNKNOWN: &str = "Signed in";
pub const MODE_ONLY_ME: &str = "Private";
pub const SOON: &str = "Soon";
pub const MODE_PARTICIPANTS: &str = "Participant network";
pub const MODE_ONLY_ME_HINT: &str = "Only your account and the accounts you invited can send jobs through this computer. The participant network is coming later.";
pub const CREDITS_TITLE: &str = "Scraping credits";
pub const CREDITS_PRIVATE_NOTE: &str = "Private use earns no credits. With the participant network, traffic other customers send through this node will earn credits that pay part of your RunHarvester bill.";
pub const FACT_EXIT: &str = "Websites see";
pub const FACT_EXIT_HINT: &str = "The address and country websites see when traffic leaves through this computer.";
pub const FACT_CHECKING: &str = "Checking…";
pub const FACT_ACCESS: &str = "Access";
pub const FACT_SHARING_FOR: &str = "Sharing for";
pub const FACT_LAST_CONNECTION: &str = "Last connection";
pub const FACT_LIMITS: &str = "Limits";
pub const FACT_NONE_TODAY: &str = "None today";
pub const FACT_NOT_SHARING: &str = "—";
pub const LIMITS_NONE: &str = "None";
pub const LIMITS_NOT_SET: &str = "No limit set";
pub const LIMITS_ON_SCHEDULE: &str = "on a schedule";

pub const TRAFFIC_TITLE: &str = "Today";
pub const TRAFFIC_SPEED: &str = "Speed now";
pub const TRAFFIC_TODAY: &str = "Traffic today";
pub const TRAFFIC_THIS_HOUR: &str = "This hour";
pub const TRAFFIC_CONNECTIONS: &str = "Connections";
pub const DETAILS_SHOW: &str = "Show details";
pub const DETAILS_HIDE: &str = "Hide details";

pub fn at_clock(time: &str) -> String {
    format!("at {time}")
}

pub fn speed_pair(down: &str, up: &str) -> String {
    format!("↓ {down}  ↑ {up} {RATE_UNIT}")
}

pub fn connections(now: u64, today: u64) -> String {
    format!("{now} now · {today} today")
}

pub fn per_day(volume: &str) -> String {
    format!("{volume} a day")
}
pub const NODE_NAME_PLACEHOLDER: &str = "Node name";

// Sidebar of the wide window.
pub const NAV_TITLE: &str = "Node";
pub const NAV_HOME: &str = "Home";
pub const NAV_ACTIVITY: &str = "Activity";
pub const NAV_ACCESS: &str = "Access";
pub const NAV_LIMITS: &str = "Limits";

// Activity: volumes only, never sites.
pub const DOWNLOAD: &str = "Download";
pub const UPLOAD: &str = "Upload";
pub const RATE_UNIT: &str = "Mbit/s";
pub const NO_TRAFFIC: &str = "No traffic right now";
pub const TODAY: &str = "Traffic today";
pub const OPEN_SESSIONS: &str = "Connections now";
pub const SESSIONS_TODAY: &str = "Connections today";
pub const HOURLY_TITLE: &str = "Traffic today by hour";
pub const HOURLY_EMPTY: &str = "No traffic yet today";
pub const HOURLY_EMPTY_HINT: &str = "Add this node to a proxy profile on runharvester.com and send a job through it.";
pub const OPEN_PROXY_PROFILES: &str = "Open proxy profiles";
pub const CHART_START: &str = "30 s ago";
pub const CHART_END: &str = "now";
pub const HOUR_TICKS: [&str; 5] = ["00", "06", "12", "18", "24"];

pub fn chart_scale(top_megabits: &str) -> String {
    format!("{top_megabits} {RATE_UNIT}")
}

pub fn hourly_max(volume: &str) -> String {
    format!("Busiest hour: {volume}")
}

pub fn of_cap_today(cap: &str) -> String {
    format!("Traffic today, of {cap}")
}

// Access.
pub const ACCESS_TITLE: &str = "People with access";
pub const ACCESS_NOTE: &str = "Private use is free for everyone listed";
pub const ACCESS_YOU: &str = "You";
pub const ACCESS_OWNER: &str = "owner";
pub const ACCESS_ACTIVE: &str = "accepted";
pub const ACCESS_PENDING: &str = "waiting";
pub const ACCESS_PENDING_INVITATION: &str = "Pending invitation";
pub const ACCESS_MANAGE: &str = "Manage sharing on the website";
pub const ACCESS_MANAGE_HINT: &str = "Invite people or remove access on runharvester.com.";
pub const ACCESS_LOAD_FAILED: &str = "Couldn’t load who has access";
pub const ACCESS_EMPTY: &str = "Nobody else can use this node yet.";
pub const ACCESS_LOADING: &str = "Loading…";
pub const ACCESS_OFFLINE: &str = "Sign in to see who can use this node.";

pub fn access_account(user_id: u64) -> String {
    format!("Account {user_id}")
}

pub fn access_id(user_id: u64) -> String {
    format!("ID {user_id}")
}

// Limits.
pub const LIMITS_TITLE: &str = "Your limits";
pub const LIMITS_NOTE: &str = "Apply to all traffic through this node";
pub const LIMIT_SPEED: &str = "Speed limit";
pub const LIMIT_DAILY_CAP: &str = "Daily data cap";
pub const LIMIT_NONE: &str = "No limit";
pub const LIMIT_SCHEDULE: &str = "Schedule";
pub const LIMIT_SCHEDULE_HINT: &str = "Click the hours when this node may carry traffic. All hours on means always.";
pub const LIMIT_BATTERY: &str = "Pause on battery power";
pub const LIMIT_BATTERY_HINT: &str = "Laptops: no traffic while unplugged, so the battery lasts.";
pub const LIMIT_METERED: &str = "Pause on metered connections";
pub const LIMIT_METERED_HINT: &str = "No traffic on a mobile hotspot or any connection Windows marks as metered.";
pub const LIMIT_UPLOAD: &str = "Upload speed";
pub const LIMIT_UPLOAD_HINT: &str = "How fast this node sends data back through your internet connection.";
pub const LIMIT_MONTHLY: &str = "Monthly data volume";
pub const LIMIT_MONTHLY_HINT: &str = "Both directions together. When it is reached the node pauses until next month.";
pub const LIMIT_UDP: &str = "Allow UDP";
pub const LIMIT_UDP_HINT: &str = "Lets browsers use QUIC (HTTP/3) through this node. Off, they fall back to TCP.";
pub const LIMIT_LAN: &str = "Allow local network connection";
pub const LIMIT_LAN_HINT: &str = "Only your own jobs can reach devices on this network. Stored on this computer only.";
pub const LIMITS_LAN_ON: &str = "local network on";
pub const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

pub fn per_month(volume: &str) -> String {
    format!("{volume} a month")
}

// Warning before the local network is opened.
pub const LAN_WARNING_TITLE: &str = "Allow local network connection?";
pub const LAN_WARNING_OPENS: &str = "Your local network opens, to your own jobs only. They can reach devices at private addresses (such as 192.168.x.x or 10.x.x.x) on any port. Nobody else gets in.";
pub const LAN_WARNING_CLOSED: &str =
    "This computer stays closed. localhost (127.0.0.1) is never reachable through the node.";
pub const LAN_WARNING_POOL: &str = "While this is on, the node does not serve anyone else’s jobs.";
pub const LAN_WARNING_CONFIRM: &str = "Allow";
pub const LAN_WARNING_CANCEL: &str = "Cancel";

pub fn limits_failed(error: &str) -> String {
    format!("Couldn’t save limits: {error}")
}

// App menu.
pub const MENU_AUTOSTART: &str = "Launch at login";
pub const MENU_AUTOSTART_HINT: &str = "Starts in the tray at sign-in";
pub const MENU_AUTO_UPDATE: &str = "Install updates automatically";
pub const MENU_AUTO_UPDATE_HINT: &str = "Signed updates, installed when idle";
pub const MENU_CHECK_UPDATES: &str = "Check for updates";
/// Replaces the two update rows above in the Store build.
pub const MENU_STORE_UPDATES: &str = "Updates are delivered by Microsoft Store";
pub const MENU_OPEN_SITE: &str = "Open runharvester.com";
pub const MENU_VERSION: &str = "Version";
pub const ABOUT_TEXT: &str = "Uses this computer as your own exit for RunHarvester jobs. It opens no inbound port, needs no admin rights and never records which sites were visited.";
pub const ABOUT_VERSION: &str = "Version";
pub const ABOUT_PLATFORM: &str = "Platform";
pub const ABOUT_DEVELOPER: &str = "Developer";
pub const ABOUT_DEVELOPER_NAME: &str = "Isentró Kft.";
pub const ABOUT_WEBSITE: &str = "Website";
pub const ABOUT_WEBSITE_URL: &str = "https://runharvester.com";
pub const ABOUT_WEBSITE_LABEL: &str = "runharvester.com";
pub const ABOUT_SUPPORT: &str = "Support";
pub const ABOUT_SUPPORT_URL: &str = "mailto:support@runharvester.com";
pub const ABOUT_SUPPORT_LABEL: &str = "support@runharvester.com";
pub const ABOUT_LICENSE: &str = "License";
pub const ABOUT_LICENSE_NAME: &str = "GPL-3.0-or-later";
pub const ABOUT_DATA: &str = "Data folder";
pub const ABOUT_CLOSE: &str = "Close";
pub const ABOUT_COPYRIGHT: &str = "© RunHarvester. All rights reserved.";
pub const MENU_SIGN_OUT: &str = "Sign out";
pub const MENU_QUIT: &str = "Quit";

// First run.
pub const SIGN_IN_TITLE: &str = "Use this computer as your own proxy";
pub const SIGN_IN_TEXT: &str = "Sign in with your RunHarvester account. Your browser opens a page that shows exactly what this app is allowed to do.";
pub const SIGN_IN_BUTTON: &str = "Sign in with browser";
pub const SIGN_IN_WAITING: &str = "Waiting for the browser…";
pub const SIGN_IN_WAITING_TEXT: &str = "Approve the sign-in in your browser, then come back here.";
pub const SIGN_IN_CANCEL: &str = "Cancel";
pub const SIGN_IN_COPY_LINK: &str = "Copy link";
pub const SIGN_IN_LINK_COPIED: &str = "Link copied";
pub const ROUTE_THIS_COMPUTER: &str = "This computer";
pub const ROUTE_RUNHARVESTER: &str = "RunHarvester";
pub const ROUTE_WEBSITES: &str = "Websites";
pub const MODE_TITLE: &str = "Who can use this node?";
pub const MODE_TEXT: &str = "Your node works right away for you and the people you invite.";
pub const MODE_ONLY_ME_TEXT: &str = "Private. Free for you and accounts you invite.";
pub const MODE_PARTICIPANTS_TEXT: &str = "Share with other customers and earn credits. Coming later.";
pub const AUTOSTART_OFFER: &str = "Launch RunHarvester Node when I sign in to this computer";
pub const CONTINUE: &str = "Continue";

pub fn step_of(step: usize, total: usize) -> String {
    format!("Step {step} of {total}")
}

pub fn sign_in_failed(error: &str) -> String {
    format!("Sign-in failed: {error}")
}

// Tray.
pub const TRAY_TURN_ON: &str = "Turn on";
pub const TRAY_TURN_OFF: &str = "Turn off";
pub const TRAY_PAUSE_HOUR: &str = "Pause for 1 hour";
pub const TRAY_OPEN: &str = "Open RunHarvester Node";
pub const CLOSE_HINT_TITLE: &str = "Still running in the tray";
pub const CLOSE_HINT_TEXT: &str =
    "Closing the window keeps your node online. Use the tray icon to open it again or to quit.";
pub const CLOSE_HINT_OK: &str = "Got it";

pub fn tray_tooltip(state: &str) -> String {
    format!("{APP_NAME} — {state}")
}
