use yew::prelude::*;
use web_sys::HtmlElement;

#[hook]
pub fn use_terminal_instance(element: NodeRef) -> Option<HtmlElement> {
    let terminal = use_state(|| None);
    
    use_effect_with(element.clone(), {
        let terminal = terminal.clone();
        move |element: &NodeRef| {
            if let Some(elem) = element.cast::<HtmlElement>() {
                terminal.set(Some(elem));
            }
            || {}
        }
    });
    
    (*terminal).clone()
}