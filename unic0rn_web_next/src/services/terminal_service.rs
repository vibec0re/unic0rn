use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window)]
    fn eval(s: &str) -> JsValue;
}

pub struct TerminalService;

impl TerminalService {
    pub fn create_terminal(element_id: &str) -> Result<JsValue, String> {
        let js_code = format!(r#"
            (() => {{
                const Terminal = window.Terminal;
                const term = new Terminal({{
                    cols: 80,
                    rows: 24,
                    theme: {{
                        background: '#0A0A0A',
                        foreground: '#00FF41',
                        cursor: '#00FF41'
                    }}
                }});
                const element = document.getElementById('{}');
                if (element) {{
                    term.open(element);
                    return term;
                }}
                return null;
            }})()
        "#, element_id);
        
        Ok(eval(&js_code))
    }
    
    pub fn write_to_terminal(terminal: &JsValue, text: &str) {
        let js_code = format!(r#"
            ((term, text) => {{
                if (term && term.write) {{
                    term.write(text);
                }}
            }})({}, '{}')
        "#, terminal.as_f64().unwrap_or(0.0), text);
        
        eval(&js_code);
    }
}