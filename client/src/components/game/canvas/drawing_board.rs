use std::{cell::RefCell, fmt::Debug, rc::Rc, time::Duration};

use common::models::player_to_server_messages::CanvasUpdateMessage;
use leptos::{leptos_dom::helpers::IntervalHandle, *};
use wasm_bindgen::{closure::Closure, Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, ImageData, MouseEvent};

use crate::{constants::SIGNAL_ACCESS_ERROR, models::messages::PlayerToServerMessage, types::CanvasUpdateMessageSignal, websocket::web_socket_connection::WebSocketConnection};

use super::color_picker::ColorPicker;

#[component]
pub fn DrawingBoard() -> impl IntoView {
    let canvas_ref: NodeRef<html::Canvas> = create_node_ref();
    let (is_drawing_getter, is_drawing_setter) = create_signal(false);
    let (color_getter, color_setter) = create_signal("black".to_string());
    let (brush_size_getter, brush_size_setter) = create_signal(("8px".to_string(), 8f64));
    let (interval_getter, interval_setter) =
        create_signal::<Option<Result<IntervalHandle, JsValue>>>(None);
    let (canvas_update_getter, canvas_update_setter) = use_context::<CanvasUpdateMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    let get_context = move || {
        let Ok(context_ok) = canvas_ref.get_untracked()?.get_context("2d") else {
            return None;
        };

        let Ok(context) = context_ok?.dyn_into::<CanvasRenderingContext2d>() else {
            return None;
        };

        let style = &JsValue::from_str(&color_getter.get_untracked());
        context.set_stroke_style(style);
        context.set_fill_style(style);
        context.set_line_width(brush_size_getter.get_untracked().1);
        context.set_line_cap("round");
        context.set_line_join("round");

        Some(context)
    };

    let init_send_interval = move || {
        let ws = use_context::<Rc<RefCell<Option<WebSocketConnection>>>>();


        Some(set_interval_with_handle(
            move || if let Some(ws) = ws.clone() {
                let Some(context) = get_context() else {
                    return;
                };
                
                spawn_local(async move {
                    match Rc::clone(&ws).borrow_mut().as_mut() {
                        Some(ws) => {
                            // TODO: figure out how to properly send canvas
                            let _ = ws.send_message(PlayerToServerMessage::CanvasUpdate(CanvasUpdateMessage {
                                canvas: Vec::new()
                                // canvas: context.get_image_data(0.0, 0.0, 800.0, 600.0).unwrap().data().0.chunks(4).filter(|chunk| chunk[3] > 0).flatten().cloned().collect()
                            })).await;
                        }
                        None => logging::warn!("Websocket was not initialized"),
                    }


                    
                });
            },
            Duration::from_millis(100),
        ))
    };

    let handle_mousedown = Closure::wrap(Box::new(move |event: MouseEvent| {
        let Some(context) = get_context() else {
            return;
        };

        let x: f64 = event.offset_x().into();
        let y: f64 = event.offset_y().into();
        
        is_drawing_setter.set(true);
        context.begin_path();
        context.move_to(x, y);
    }) as Box<dyn FnMut(_)>);

    let handle_mousemove = Closure::wrap(Box::new(move |event: MouseEvent| {
        let Some(context) = get_context() else {
            return;
        };

        if is_drawing_getter.get_untracked() {
            let x: f64 = event.offset_x().into();
            let y: f64 = event.offset_y().into();

            context.line_to(x, y);
            context.stroke();
        }
    }) as Box<dyn FnMut(_)>);

    let handle_mouseup_mouseleave = Closure::wrap(Box::new(move |_: MouseEvent| {
        is_drawing_setter.set(false);
    }) as Box<dyn FnMut(_)>);

    let on_clear = move || {
        if let Some(context) = get_context() {
            context.clear_rect(0.0, 0.0, 800.0, 600.0);
        };
    };

    create_effect(move |_| {
        let Some(canvas) = canvas_ref.get_untracked() else {
            return;
        };

        let _ = canvas.add_event_listener_with_callback(
            "mousedown",
            handle_mousedown.as_ref().unchecked_ref(),
        );

        let _ = canvas.add_event_listener_with_callback(
            "mousemove",
            handle_mousemove.as_ref().unchecked_ref(),
        );

        let _ = canvas.add_event_listener_with_callback(
            "mouseleave",
            handle_mouseup_mouseleave.as_ref().unchecked_ref(),
        );

        let _ = canvas.add_event_listener_with_callback(
            "mouseup",
            handle_mouseup_mouseleave.as_ref().unchecked_ref(),
        );
    });

    create_effect(move |_| {
        if is_drawing_getter.get() {
            interval_setter.set(init_send_interval());
        } else {
            interval_getter
                .get_untracked()
                .map(|maybe_interval| maybe_interval.map(|interval| interval.clear()));
        }
    });

    create_effect(move |_| {
        logging::log!("setting canvas");
        if let Some(canvas_data) = canvas_update_getter.get() {
            if let Some(context) = get_context() {
                // TODO: Figure out how to set received canvas
                // let clamped = Clamped(&canvas_data.canvas[..]);
                // let image_data = ImageData::new_with_u8_clamped_array_and_sh(clamped, 800, 600).unwrap();
                // let _ = context.put_image_data(&image_data, 0.0, 0.0);
            }

            
        }

        
    });

    view! {
        <div class="mx-auto">
            <canvas
                id="drawingBoard"
                width="800"
                height="600"
                class="bg-white rounded-lg"
                node_ref=canvas_ref
            ></canvas>
            <ColorPicker color_getter color_setter brush_size_getter brush_size_setter on_clear/>
        </div>
    }
}
