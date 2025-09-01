mod home;
use common::{get_server_ip, get_server_port};
pub use home::Home;

mod todo;
use leptos::prelude::*;
pub use todo::Todo;

pub async fn post<T: serde::de::DeserializeOwned>(
    url: &str,
    payload: impl serde::Serialize,
) -> Result<T, ServerFnError> {
    let url = format!("http://{}:{}{}", get_server_ip(), get_server_port(), url);

    let response = gloo_net::http::Request::post(&url)
        .json(&payload)?
        .send()
        .await?;

    if response.status() >= 300 {
        let message = response.text().await.unwrap_or("Server Error".into());
        return Err(ServerFnError::ServerError(message));
    }

    let data: T = response.json().await?;
    Ok(data)
}

#[component]
pub fn Try(children: Children) -> impl IntoView {
    view! {
        <Transition>
            <ErrorBoundary fallback=|errors| {
                view! {
                    <div>
                        {errors
                            .get()
                            .into_iter()
                            .map(|(_, e)| {
                                view! { <p>{move || e.to_string()}</p> }
                            })
                            .collect_view()}
                    </div>
                }
            }>{children()}
            </ErrorBoundary>
        </Transition>
    }
}
