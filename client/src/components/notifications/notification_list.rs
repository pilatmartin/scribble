use crate::{
    components::notifications::notification::Notification, constants::SIGNAL_ACCESS_ERROR,
    models::notification::NotificationData, types::NotificationSignal,
};
use leptos::*;
use rand::Rng;

#[component]
pub fn NotificationList() -> impl IntoView {
    let (notifications, set_notifications) = create_signal::<Vec<NotificationData>>(Vec::new());

    let (notification, _) = use_context::<NotificationSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(notification) = notification() {
            set_notifications.update(|notifications| {
                notifications.push(NotificationData {
                    id: rand::thread_rng().gen_range(0..100),
                    notification_type: notification.notification_type,
                    message: notification.message,
                })
            });
        }
    });

    view! {
        <div class="absolute top-5 right-5">
            <For
                each=move || notifications.get()
                key=|notification| notification.id
                children=move |notification| {
                    view! { <Notification notif=notification set_notifications=set_notifications/> }
                }
            />

        </div>
    }
}
