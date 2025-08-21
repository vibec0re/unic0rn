use yew::prelude::*;
use crate::contexts::use_theme;

#[function_component(Settings)]
pub fn settings() -> Html {
    let theme_ctx = use_theme();
    
    let on_toggle_glow = {
        let theme_ctx = theme_ctx.clone();
        Callback::from(move |_| {
            theme_ctx.dispatch(crate::contexts::theme_context::ThemeAction::ToggleGlow);
        })
    };
    
    let on_toggle_scanlines = {
        let theme_ctx = theme_ctx.clone();
        Callback::from(move |_| {
            theme_ctx.dispatch(crate::contexts::theme_context::ThemeAction::ToggleScanlines);
        })
    };
    
    let on_toggle_animations = {
        let theme_ctx = theme_ctx.clone();
        Callback::from(move |_| {
            theme_ctx.dispatch(crate::contexts::theme_context::ThemeAction::ToggleAnimations);
        })
    };
    
    html! {
        <div class="p-4">
            <h1 class="text-2xl text-cyan-400 neon-text mb-4">
                {"⚙️ Settings"}
            </h1>
            
            <div class="cyber-panel p-4 max-w-2xl">
                <h2 class="text-xl text-purple-400 mb-4">{"Theme"}</h2>
                
                <div class="space-y-2">
                    <label class="flex items-center gap-2">
                        <input 
                            type="checkbox" 
                            checked={theme_ctx.cyber_glow}
                            onchange={on_toggle_glow}
                        />
                        <span>{"Cyber Glow Effects"}</span>
                    </label>
                    
                    <label class="flex items-center gap-2">
                        <input 
                            type="checkbox" 
                            checked={theme_ctx.scanlines}
                            onchange={on_toggle_scanlines}
                        />
                        <span>{"Scanline Animation"}</span>
                    </label>
                    
                    <label class="flex items-center gap-2">
                        <input 
                            type="checkbox" 
                            checked={theme_ctx.animations}
                            onchange={on_toggle_animations}
                        />
                        <span>{"Enable Animations"}</span>
                    </label>
                </div>
            </div>
        </div>
    }
}