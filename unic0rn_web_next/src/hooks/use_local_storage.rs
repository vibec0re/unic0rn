use yew::prelude::*;
use gloo::storage::{LocalStorage, Storage};

#[hook]
pub fn use_local_storage<T>(key: &str) -> (Option<T>, Callback<T>)
where
    T: serde::de::DeserializeOwned + serde::Serialize + Clone + 'static,
{
    let value = use_state(|| {
        LocalStorage::get::<T>(key).ok()
    });
    
    let key = key.to_string();
    let setter = {
        let value = value.clone();
        Callback::from(move |new_value: T| {
            let _ = LocalStorage::set(&key, &new_value);
            value.set(Some(new_value));
        })
    };
    
    ((*value).clone(), setter)
}