use crate::{
    constants::NOTIFICATION_LENGTH,
    models::notification::{NotificationData, NotificationType},
};
use leptos::*;

#[component]
pub fn Notification(
    notif: NotificationData,
    set_notifications: WriteSignal<Vec<NotificationData>>,
    #[prop(default = true)] auto_close: bool,
) -> impl IntoView {
    let on_delete = move |id: usize| {
        set_notifications.update(|notifications| {
            if let Some(idx) = notifications
                .iter()
                .position(|notification| notification.id == id)
            {
                notifications.remove(idx);
            }
        })
    };

    create_effect(move |_| {
        if auto_close {
            set_timeout(move || on_delete(notif.id), NOTIFICATION_LENGTH)
        }
    });

    view! {
        <div
            class=("bg-blue-400", move || notif.notification_type == NotificationType::Info)
            class=("bg-green-400", move || notif.notification_type == NotificationType::Success)
            class=("bg-orange-400", move || notif.notification_type == NotificationType::Warning)
            class=("bg-red-400", move || notif.notification_type == NotificationType::Error)
            class="flex font-semibold m-1 rounded-lg"
        >
            <p class="p-4">{notif.message}</p>
            <button
                type="button"
                class="p-4 border-l border-black"
                on:click=move |_| on_delete(notif.id)
            >
                X
            </button>
        </div>
    }
}
