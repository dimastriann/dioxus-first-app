mod todo;

use dioxus::prelude::*;

use crate::todo::{InputTask, TodoList};

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_context_provider(|| Signal::new(Vec::<Todo>::new()));
    rsx!(
        document::Stylesheet { href: MAIN_CSS },
        header { 
            h1 { "Todo List w Dioxus" },
            p { "Organize your tasks and stay productive!" }
         },
         InputTask {  }
         TodoList {  }
    )
}

#[derive(Clone, Debug, PartialEq)]
struct Todo {
    id: String,
    title: String,
    // description: String,
    is_completed: bool
}
