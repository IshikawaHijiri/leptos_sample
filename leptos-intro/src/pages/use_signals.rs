use crate::components::counter_btn::Button;
use leptos::prelude::*;
use leptos::logging;

/// Signals demo Home Page
#[component]
pub fn UseSignals() -> impl IntoView {
    // useState 相当
    let (count, set_count) = signal(0);
    let (step, set_step) = signal(1);

    // useMemo 相当: count * step を常に再計算
    let double = Memo::new(move |_| count.get() * step.get());

    // useEffect 相当: count が変わるたびにログ
    Effect::new(move |_| {
        logging::log!("count changed: {}", count.get());
    });

    view! {
        <div class="container">
            <h1>"Leptos Signals Demo"</h1>

            <p>"Count: " {count}</p>
            <p>"Step: " {step}</p>
            <p>"Count x Step (memo): " {double}</p>

            <div class="buttons">
                <button on:click=move |_| set_count.update(|c| *c += 1)>
                    "+1"
                </button>

                <button on:click=move |_| set_count.update(|c| *c -= 1)>
                    "-1"
                </button>

                <button on:click=move |_| set_step.update(|s| *s += 1)>
                    "Step +1"
                </button>
            </div>
            <hr/>
        </div>
    }
}