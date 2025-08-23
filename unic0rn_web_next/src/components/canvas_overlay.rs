use yew::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

#[derive(Properties, Clone, PartialEq)]
pub struct CanvasOverlayProps {
    pub visible: bool,
    pub canvas_id: String,
}

pub enum CanvasCommand {
    Clear,
    Blit { x: u32, y: u32, width: u32, height: u32, data: Vec<u8> },
}

pub struct CanvasOverlay {
    canvas_ref: NodeRef,
    context: Option<CanvasRenderingContext2d>,
}

pub enum Msg {
    Initialize,
    ExecuteCommand(CanvasCommand),
}

impl Component for CanvasOverlay {
    type Message = Msg;
    type Properties = CanvasOverlayProps;

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::Initialize);
        Self {
            canvas_ref: NodeRef::default(),
            context: None,
        }
    }

    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Initialize => {
                if let Some(canvas) = self.canvas_ref.cast::<HtmlCanvasElement>() {
                    canvas.set_width(640);
                    canvas.set_height(480);
                    
                    if let Ok(Some(context)) = canvas.get_context("2d") {
                        if let Ok(context) = context.dyn_into::<CanvasRenderingContext2d>() {
                            // Set image smoothing off for crisp pixels
                            let _ = js_sys::Reflect::set(
                                &context,
                                &JsValue::from_str("imageSmoothingEnabled"),
                                &JsValue::from_bool(false),
                            );
                            
                            // Initial clear to black
                            context.set_fill_style(&JsValue::from_str("#0A0A0A"));
                            context.fill_rect(0.0, 0.0, 640.0, 480.0);
                            
                            // Initialize window variables for canvas control
                            let init_script = r#"
                                if (!window.canvasVisible) {
                                    window.canvasVisible = {};
                                }
                            "#;
                            let _ = js_sys::eval(init_script);
                            
                            self.context = Some(context);
                        }
                    }
                }
                true
            }
            Msg::ExecuteCommand(cmd) => {
                if let Some(ctx) = &self.context {
                    match cmd {
                        CanvasCommand::Clear => {
                            ctx.set_fill_style(&JsValue::from_str("#0A0A0A"));
                            ctx.fill_rect(0.0, 0.0, 640.0, 480.0);
                        }
                        CanvasCommand::Blit { x, y, width, height, data } => {
                            // Create ImageData from RGB888 data
                            if data.len() == (width * height * 3) as usize {
                                // Convert RGB888 to RGBA8888
                                let mut rgba_data = Vec::with_capacity((width * height * 4) as usize);
                                for chunk in data.chunks(3) {
                                    rgba_data.push(chunk[0]); // R
                                    rgba_data.push(chunk[1]); // G
                                    rgba_data.push(chunk[2]); // B
                                    rgba_data.push(255);      // A
                                }
                                
                                // Create ImageData and draw to canvas
                                let clamped = wasm_bindgen::Clamped(&rgba_data[..]);
                                if let Ok(image_data) = web_sys::ImageData::new_with_u8_clamped_array_and_sh(
                                    clamped,
                                    width,
                                    height,
                                ) {
                                    let _ = ctx.put_image_data(&image_data, x as f64, y as f64);
                                }
                            }
                        }
                    }
                }
                true
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let container_class = if ctx.props().visible { 
            "canvas-overlay-container canvas-overlay-visible" 
        } else { 
            "canvas-overlay-container" 
        };
        
        html! {
            <div class={container_class}>
                <canvas
                    ref={self.canvas_ref.clone()}
                    id={ctx.props().canvas_id.clone()}
                    class="int10h-canvas canvas-overlay-canvas"
                    width="640"
                    height="480"
                />
                <div class="canvas-scanlines" />
                <div class="canvas-glow" />
            </div>
        }
    }

    fn rendered(&mut self, ctx: &Context<Self>, first_render: bool) {
        if first_render {
            ctx.link().send_message(Msg::Initialize);
        }
    }
}

impl CanvasOverlay {
    pub fn clear(&mut self, ctx: &Context<Self>) {
        ctx.link().send_message(Msg::ExecuteCommand(CanvasCommand::Clear));
    }
    
    pub fn blit(&mut self, ctx: &Context<Self>, x: u32, y: u32, width: u32, height: u32, data: Vec<u8>) {
        ctx.link().send_message(Msg::ExecuteCommand(CanvasCommand::Blit { x, y, width, height, data }));
    }
}