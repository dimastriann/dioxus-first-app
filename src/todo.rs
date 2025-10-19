use dioxus::{logger::tracing, prelude::*};
// use uuid::Uuid;

use crate::Todo;

#[component]
pub fn TodoList() -> Element {
    let mut todo_list = use_context::<Signal<Vec<Todo>>>();
    tracing::info!("todo list {:?}", todo_list);

    let toggle_completed = move |todos: &mut Signal<Vec<Todo>>, todo_id: &str| {
        for mut todo in todos.iter_mut() {
            if todo.id == todo_id {
                todo.is_completed = !todo.is_completed;
            }
        }
    };

    let delete_todo = move |todos: &mut Signal<Vec<Todo>>, todo_id: &str| {
        todos.retain(|todo| todo.id != todo_id);
    };

    rsx!(
        div {
            class: "todo-list",
            table {
                id: "todoTable",
                thead {
                    tr {
                        th { "DONE" }
                        th { "ID" }
                        th { "TITLE" }
                        // th { "DESCRIPTION" }
                        th {  }
                     }
                },
                tbody {
                    id: "todoList",
                    for todo in todo_list() {
                        tr {
                            class: if !todo.is_completed {"todo-item"} else {"todo-item completed"},
                            td {
                                input {
                                    r#type: "checkbox",
                                    class: "todo-checkbox" ,
                                    checked: todo.is_completed,
                                    oninput: {
                                        let todo_id = todo.id.clone();
                                        move |_| toggle_completed(&mut todo_list, &todo_id)
                                    }
                                }
                            }
                            td { "{todo.id}" },
                            td { class: "task-text", "{todo.title}" },
                            // td { class: "task-text", "{todo.description}" }
                            button {
                                class: "delete-btn",
                                onclick: {
                                    let todo_id = todo.id.clone();
                                    move |_| delete_todo(&mut todo_list, &todo_id)
                                },
                                "Delete"
                            }
                         }
                    }
                 }

            }
        }
    )
}

#[component]
pub fn InputTask() -> Element {
    let mut input = use_signal(|| String::from(""));
    let mut error = use_signal(|| bool::from(false));
    let mut todo_list = use_context::<Signal<Vec<Todo>>>();

    let get_id = |todos: Signal<Vec<Todo>>| {
        todos
            .last()
            .and_then(|todo| todo.id.parse::<i32>().ok())
            .map(|id| (id + 1).to_string())
            .unwrap_or_else(|| "1".to_string())
    };

    rsx!(
        div {
            class: "input-section",
            div {
                class: "input-container",
                input {
                    r#type: "text",
                    placeholder: "Add a new task...",
                    id: "taskInput" ,
                    value: input,
                    oninput: move |e| input.set(e.value()),
                    onkeyup: move |e| {
                        if e.key().to_string() == "Enter".to_string() {
                            tracing::info!("Enter button clicked.")
                        }

                    }
                }

                button {
                    id: "addBtn",
                    onclick: move |_e| {
                        if input.to_string().is_empty() {
                            error.set(true);
                            return;
                        }
                        error.set(false);
                        todo_list.push(Todo {
                            id: get_id(todo_list),
                            title: input.to_string(),
                            // description: input.to_string(),
                            is_completed: false,
                        });
                        input.set("".to_string())
                    },
                    "Add Task",
                }
             }
             if error() {
                div { class: "error", "*Task title must be set." }
            }
         }
    )
}
