use leptos::*;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, MouseEvent};

use super::color_picker::ColorPicker;

#[component]
pub fn DrawingBoard() -> impl IntoView {
    let canvas_ref: NodeRef<html::Canvas> = create_node_ref();
    let (is_drawing_getter, is_drawing_setter) = create_signal(false);
    let (color_getter, color_setter) = create_signal("black".to_string());
    let (brush_size_getter, brush_size_setter) = create_signal(("8px".to_string(), 8f64));

    let get_context = move || {
        let canvas = canvas_ref.get_untracked().unwrap();
        let context = canvas
            .get_context("2d")
            .expect("Unable to get canvas context.")
            .unwrap()
            .dyn_into::<CanvasRenderingContext2d>()
            .unwrap();

        let style = &JsValue::from_str(&color_getter.get_untracked());
        context.set_stroke_style(style);
        context.set_fill_style(style);
        context.set_line_cap("round");
        context.set_line_width(brush_size_getter.get_untracked().1);
        context.set_line_join("round");

        context
    };

    let handle_mousedown = Closure::wrap(Box::new(move |event: MouseEvent| {
        let context = get_context();
        let x: f64 = event.offset_x().into();
        let y: f64 = event.offset_y().into();

        is_drawing_setter.set(true);
        context.begin_path();
        context.move_to(x, y);
    }) as Box<dyn FnMut(_)>);

    let handle_mousemove = Closure::wrap(Box::new(move |event: MouseEvent| {
        let context = get_context();
        if is_drawing_getter.get_untracked() {
            let x: f64 = event.offset_x().into();
            let y: f64 = event.offset_y().into();

            context.line_to(x, y);
            context.stroke();
        }
    }) as Box<dyn FnMut(_)>);

    let handle_mouseup = Closure::wrap(Box::new(move |_: MouseEvent| {
        is_drawing_setter.set(false);
    }) as Box<dyn FnMut(_)>);

    let on_clear = move || {
        let context = get_context();
        context.clear_rect(0.0, 0.0, 800.0, 600.0);
    };

    create_effect(move |_| {
        let canvas = canvas_ref.get_untracked().unwrap();

        let _ = canvas.add_event_listener_with_callback(
            "mousedown",
            handle_mousedown.as_ref().unchecked_ref(),
        );
        let _ = canvas.add_event_listener_with_callback(
            "mousemove",
            handle_mousemove.as_ref().unchecked_ref(),
        );
        let _ = canvas
            .add_event_listener_with_callback("mouseup", handle_mouseup.as_ref().unchecked_ref());
    });

    view! {
        <div class="order-1 mx-auto xl:order-2">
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
