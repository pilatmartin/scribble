use std::{borrow::Borrow, cell::RefCell, rc::Rc};

use common::models::{
    canvas::{Path, Point},
    messages::bidirectional::CanvasUpdateMessage,
};
use leptos::{html::Canvas, *};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, MouseEvent};

use crate::{
    constants::{
        CANVAS_HEIGHT, CANVAS_PIXEL_BUFFER_SIZE, CANVAS_WIDTH, DEFAULT_BRUSH_COLOR,
        DEFAULT_BRUSH_SIZE_PX, SIGNAL_ACCESS_ERROR,
    },
    models::messages::PlayerToServerMessage,
    types::{CanvasUpdateMessageSignal, TurnStartMessageSignal},
    websocket::web_socket_connection::WebSocketConnection,
};

use super::color_picker::ColorPicker;

#[component]
pub fn DrawingBoard() -> impl IntoView {
    let canvas_ref: NodeRef<html::Canvas> = create_node_ref();
    let (is_drawing_getter, is_drawing_setter) = create_signal(false);
    let (brush_color_getter, brush_color_setter) = create_signal(DEFAULT_BRUSH_COLOR.to_string());
    let (brush_size_getter, brush_size_setter) = create_signal(DEFAULT_BRUSH_SIZE_PX);
    let (canvas_update_getter, _) =
        use_context::<CanvasUpdateMessageSignal>().expect(SIGNAL_ACCESS_ERROR);
    let (canvas_path_getter, canvas_path_setter) = create_signal::<Vec<Point>>(vec![]);

    let (canvas_enabled, set_canvas_enabled) = create_signal(false);
    let (turn_start_message, _) =
        use_context::<TurnStartMessageSignal>().expect(SIGNAL_ACCESS_ERROR);

    create_effect(move |_| {
        if let Some(turn_start) = turn_start_message.get() {
            set_canvas_enabled.set(turn_start.drawing);
        }
    });

    let set_style = move |context: &CanvasRenderingContext2d| {
        let style = &JsValue::from_str(&brush_color_getter.get_untracked());
        context.set_stroke_style(style);
        context.set_fill_style(style);
        context.set_line_width(brush_size_getter.get_untracked());
        context.set_line_cap("round");
        context.set_line_join("round");
    };

    let get_context = move || {
        let Ok(context_ok) = canvas_ref.get_untracked()?.get_context("2d") else {
            return None;
        };

        let Ok(context) = context_ok?.dyn_into::<CanvasRenderingContext2d>() else {
            return None;
        };

        set_style(&context);

        Some(context)
    };

    let clear_context = |context: &CanvasRenderingContext2d| {
        context.clear_rect(0.0, 0.0, CANVAS_WIDTH, CANVAS_HEIGHT)
    };

    let send_canvas_update = move |message: CanvasUpdateMessage| {
        if !canvas_enabled.get_untracked() {
            return;
        }

        let ws = use_context::<Rc<RefCell<Option<WebSocketConnection>>>>();
        if let Some(ws) = ws.clone() {
            spawn_local(async move {
                match Rc::clone(&ws).borrow_mut().as_mut() {
                    Some(ws) => {
                        let _ = ws
                            .send_message(PlayerToServerMessage::CanvasUpdate(message))
                            .await;
                    }
                    None => logging::warn!("Websocket was not initialized"),
                }
            });
        }
    };

    let register_mousedown_listener = move |canvas: &HtmlElement<Canvas>| {
        let handle_mousedown = Closure::wrap(Box::new(move |event: MouseEvent| {
            let Some(context) = get_context() else {
                return;
            };

            let x: f64 = event.offset_x().into();
            let y: f64 = event.offset_y().into();

            is_drawing_setter.set_untracked(true);
            context.begin_path();
            context.move_to(x, y);
        }) as Box<dyn FnMut(_)>);

        let _ = canvas.add_event_listener_with_callback(
            "mousedown",
            handle_mousedown.as_ref().unchecked_ref(),
        );

        handle_mousedown.forget();
    };

    let register_mousemove_listener = move |canvas: &HtmlElement<Canvas>| {
        let handle_mousemove = Closure::wrap(Box::new(move |event: MouseEvent| {
            let Some(context) = get_context() else {
                return;
            };

            if is_drawing_getter.get_untracked() {
                let x: f64 = event.offset_x().into();
                let y: f64 = event.offset_y().into();

                canvas_path_setter.update(|path| {
                    path.push(Point { x, y });

                    // remove already sent Point
                    if path.len() > CANVAS_PIXEL_BUFFER_SIZE {
                        path.remove(0);
                    }
                });
                context.line_to(x, y);
                context.stroke();
            }
        }) as Box<dyn FnMut(_)>);

        let _ = canvas.add_event_listener_with_callback(
            "mousemove",
            handle_mousemove.as_ref().unchecked_ref(),
        );

        handle_mousemove.forget();
    };

    let register_mouseup_listener = move |canvas: &HtmlElement<Canvas>| {
        let handle_mouseup = Closure::wrap(Box::new(move |_: MouseEvent| {
            is_drawing_setter.set(false);

            let path = canvas_path_getter.get_untracked();
            canvas_path_setter.set(vec![]);

            let message = CanvasUpdateMessage {
                path: Some(Path {
                    path,
                    style: brush_color_getter.get_untracked(),
                    size: brush_size_getter.get_untracked(),
                }),
                clear: false,
            };

            // send leftover pixels
            send_canvas_update(message);
        }) as Box<dyn FnMut(_)>);

        let _ = canvas.add_event_listener_with_callback(
            "mouseup",
            handle_mouseup.borrow().as_ref().unchecked_ref(),
        );

        handle_mouseup.forget();
    };

    let register_document_mouseup_listener = move |canvas: &HtmlElement<Canvas>| {
        let canvas = canvas.clone();
        
        // prevents issues with moving mouse outside of canvas while drawing
        let handle_document_mouseup = move |event: MouseEvent| {
            if !is_drawing_getter.get_untracked() {
                return;
            }

            let rect = canvas.get_bounding_client_rect();
            let is_x = rect.left() <= event.x() as f64 && rect.right() >= event.x() as f64;
            let is_y = rect.top() <= event.y() as f64 && rect.bottom() >= event.y() as f64;

            if is_x && is_y {
                // do not trigger when on canvas
                return;
            }

            // stop drawing when user lifts mouse outside of canvas
            is_drawing_setter.set_untracked(false);
            canvas_path_setter.set_untracked(vec![]);
        };

        let _ = window_event_listener(ev::mouseup, handle_document_mouseup);
    };

    let on_clear = move || {
        if let Some(context) = get_context() {
            let message = CanvasUpdateMessage {
                path: None,
                clear: true,
            };

            send_canvas_update(message);
            clear_context(&context);
        };
    };

    // register mouse events
    create_effect(move |_| {
        let Some(canvas) = canvas_ref.get_untracked() else {
            return;
        };

        register_mouseup_listener(&canvas);
        register_mousedown_listener(&canvas);
        register_mousemove_listener(&canvas);
        register_document_mouseup_listener(&canvas);
    });

    // send data after buffer is filled
    create_effect(move |_| {
        let path = canvas_path_getter.get();

        if path.len() < CANVAS_PIXEL_BUFFER_SIZE {
            return;
        }

        let path = canvas_path_getter.get_untracked();

        let message = CanvasUpdateMessage {
            path: Some(Path {
                path,
                style: brush_color_getter.get_untracked(),
                size: brush_size_getter.get_untracked(),
            }),
            clear: false,
        };

        send_canvas_update(message);
    });

    // react to incoming canvas updates
    create_effect(move |_| {
        if let Some(canvas_data) = canvas_update_getter.get() {
            let Some(context) = get_context() else {
                return;
            };

            if canvas_data.clear {
                clear_context(&context);
                return;
            }

            let Some(path) = canvas_data.path else {
                return;
            };

            brush_color_setter.set_untracked(path.style);
            brush_size_setter.set_untracked(path.size);
            set_style(&context);

            if let Some(first_point) = path.path.first() {
                context.move_to(first_point.x, first_point.y);
            }

            context.begin_path();
            path.path.into_iter().for_each(|point| {
                context.line_to(point.x, point.y);
                context.stroke();
            });
            context.close_path();
        }
    });

    view! {
        <div class="mx-auto">
            <canvas
                id="drawingBoard"
                width=CANVAS_WIDTH
                height=CANVAS_HEIGHT
                class=("pointer-events-none", move || !canvas_enabled.get())
                class="bg-white rounded-lg"
                node_ref=canvas_ref
            ></canvas>
            <Show when=move || canvas_enabled.get()>
                <ColorPicker
                    brush_color_getter
                    brush_color_setter
                    brush_size_getter
                    brush_size_setter
                    on_clear
                />
            </Show>
        </div>
    }
}
