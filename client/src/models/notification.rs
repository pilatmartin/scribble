#[derive(Clone)]
pub struct Notification {
    pub notification_type: NotificationType,
    pub message: String,
}

#[derive(Clone)]
pub struct NotificationData {
    pub id: usize,
    pub notification_type: NotificationType,
    pub message: String,
}

#[derive(Clone, PartialEq, Copy)]
#[allow(dead_code)]
pub enum NotificationType {
    Info,
    Success,
    Warning,
    Error,
}
