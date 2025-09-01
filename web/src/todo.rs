use common::{TodoCreateInput, TodoOutput, TodoSearchInput};
use leptos::{either::Either, prelude::*};

use crate::{Try, post};

#[component]
pub fn Todo() -> impl IntoView {
    let todo_status_filter = RwSignal::new(0i8);
    let new_todo = RwSignal::new(String::new());

    let add_todo = Action::new_local(|title: &String| {
        let title = title.to_owned();
        async move {
            let payload = TodoCreateInput { title };
            post::<TodoOutput>("/todo/create", payload).await
        }
    });

    let complete_todo = Action::new_local(|id: &i64| {
        let id = id.to_owned();
        async move { post::<TodoOutput>(&format!("/todo/complete/{}", id), ()).await }
    });

    let todos = LocalResource::new(move || async move {
        add_todo.version().get();
        complete_todo.version().get();
        let is_active = todo_status_filter.get();
        let payload = TodoSearchInput { is_active };
        post::<Vec<TodoOutput>>("/todo/list", payload).await
    });

    view! {
        <div class="max-w-4xl mx-auto space-y-4">
            <h1 class="text-3xl font-bold">Todo List</h1>

            <AddTodoInput new_todo add_todo />
            <TodoStatusFilter todo_status_filter />

            <section>
                <div class="flow-root">
                    <div class="-my-3 flex flex-col items-start divide-y divide-gray-200">
                        <Try>
                            {move || {
                                Suspend::new(async move {
                                    todos
                                        .await
                                        .map(|todos| {
                                            if todos.is_empty() {
                                                let v = view! {
                                                    <div class="text-center">
                                                        <p class="text-gray-500">"No todos found."</p>
                                                    </div>
                                                };
                                                Either::Left(v)
                                            } else {
                                                let v = todos
                                                    .into_iter()
                                                    .map(|todo| view! { <TodoItem todo complete_todo /> })
                                                    .collect_view();
                                                Either::Right(v)
                                            }
                                        })
                                })
                            }}
                        </Try>
                    </div>
                </div>
            </section>
        </div>
    }
}

#[component]
fn AddTodoInput(
    new_todo: RwSignal<String>,
    add_todo: Action<String, Result<TodoOutput, ServerFnError>>,
) -> impl IntoView {
    Effect::new(move || {
        add_todo.version().get();
        new_todo.set(String::new());
    });

    view! {
        <section>
            <div class="flex items-center space-x-3">
                <input
                    type="text"
                    class="w-128 h-8 border border-black rounded-md px-3"
                    placeholder="Add todo here"
                    bind:value=new_todo
                />
                <button
                    class="bg-gray-300 px-3 py-1 rounded-md hover:bg-gray-600"
                    on:click=move |_| {
                        add_todo.dispatch(new_todo.get());
                    }
                >
                    "Add Todo"
                </button>
            </div>
        </section>
    }
}

#[component]
fn TodoStatusFilter(todo_status_filter: RwSignal<i8>) -> impl IntoView {
    view! {
        <div class="space-x-3 mt-10">
            <span class="">Todo Status:</span>
            <label for="todo_status_active" class="space-x-1">
                <input
                    type="radio"
                    name="todo_status"
                    value="active"
                    id="todo_status_active"
                    checked
                    on:change=move |_| todo_status_filter.set(0)
                />
                <span>"Active"</span>
            </label>
            <label for="todo_status_completed" class="space-x-1">
                <input
                    type="radio"
                    name="todo_status"
                    value="completed"
                    id="todo_status_completed"
                    on:change=move |_| todo_status_filter.set(1)
                />
                <span>"Completed"</span>
            </label>
            <label for="todo_status_all" class="space-x-1">
                <input
                    type="radio"
                    name="todo_status"
                    value="all"
                    id="todo_status_all"
                    on:change=move |_| todo_status_filter.set(-1)
                />
                <span>"All"</span>
            </label>
        </div>
    }
}

#[component]
fn TodoItem(
    todo: TodoOutput,
    complete_todo: Action<i64, Result<TodoOutput, ServerFnError>>,
) -> impl IntoView {
    view! {
        <label for=todo.id class="inline-flex items-start gap-3 py-3">
            <input
                type="checkbox"
                class="my-0.5 size-5 rounded border-gray-300 shadow-sm"
                id=todo.id
                checked=move || todo.is_active
                disabled=move || todo.is_active
                on:change=move |_| {
                    complete_todo.dispatch(todo.id);
                }
            />
            <div>
                <span class="font-medium " class:line-through=todo.is_active>
                    {todo.title}
                </span>
                <p class="mt-0.5 text-sm text-gray-400">{todo.created_at}</p>
            </div>
        </label>
    }
}
