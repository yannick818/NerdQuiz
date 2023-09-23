use nq_logic::timestamp::Timestamp;
use yew::{prelude::*, platform};
use reqwest;
use crate::pages::background::*;
use crate::link::Link;

pub struct TimingComp {
    pub timestamps: Vec<Timestamp>
}

pub enum Msg {
    Refresh(Vec<Timestamp>),
    UpdateTable,
    Filter,
    Clear,
}

impl Component for TimingComp { 
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Self::Message::UpdateTable);
        TimingComp {  timestamps: Vec::new() }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Refresh(new_vec) => {
                self.timestamps = new_vec;
                true
            }
            Msg::Filter => {
                let callback = ctx.link().callback(|_| -> Self::Message { 
                    Self::Message::UpdateTable
                });

                let task = async move {

                    filter_timings().await;
                    callback.emit(())
                };

                platform::spawn_local(task);
                false

            }
            Msg::Clear => {
                let callback = ctx.link().callback(|_| -> Self::Message { 
                    Self::Message::UpdateTable
                });

                let task = async move {

                    clear_timings().await;
                    callback.emit(())
                };

                platform::spawn_local(task);
                false
            }
            Msg::UpdateTable => {

                let callback = ctx.link().callback(|new_data| -> Self::Message { 
                    Self::Message::Refresh(new_data)
                });

                let task = async move {

                    let data = get_timings().await;
                    callback.emit(data)
                };

                platform::spawn_local(task);
                false
            }
        }
    }


    fn view(&self, ctx: &Context<Self>) -> Html {
        
        let link = ctx.link().clone();
        let cb_filter = move |msg: Self::Message| link.send_message(msg);
        let cb_clear = cb_filter.clone();

        let table = html! {
            <div class="hero">
            <div class="container buttons">
                <button class="button is-fullwidth is-bold has-text-weight-bold"
                    onclick={move |_| cb_filter(Self::Message::Filter)}
                    href={"http://192.168.42.117:8080/api/timestamp/filter"}>
                    {"Filter"}
                </button>
                <button class="button is-fullwidth is-bold has-text-weight-bold"
                    onclick={move |_| cb_clear(Self::Message::Clear)}
                    href={"http://192.168.42.117:8080/api/timestamp/clear"}>
                    {"Clear"}
                </button>
                <a class="button is-fullwidth is-bold has-text-weight-bold"
                    href={Link::Timings.route()}>
                    {"Refresh"}
                </a>
            </div>
            <table class="table">
                <thead>
                <tr>
                    <th>{"Player"}</th>
                    <th>{"Timing"}</th>
                </tr>
                </thead>
                <tbody>
                    { self.timestamps.iter().map(move |ts| {
                        html! {
                            <tr>
                                <td>{ts.name.clone()}</td>
                                <td>{ts.timestamp.clone()}</td>
                            </tr>
                        }
                    } ).collect::<Html>()
                    }

                </tbody>
            </table>
            </div>
        };
        add_background(table)
    }


}

async fn get_timings() -> Vec<Timestamp> {

    reqwest::get("http://192.168.42.117:8080/api/timestamp/get")
        .await
        .unwrap()
        .json::<Vec<Timestamp>>()
        .await
        .unwrap()

}
async fn filter_timings() -> () {

    reqwest::Client::new()
        .post("http://192.168.42.117:8080/api/timestamp/filter")
        .send()
        .await
        .unwrap();

}
async fn clear_timings() -> () {

    reqwest::Client::new()
        .post("http://192.168.42.117:8080/api/timestamp/clear")
        .send()
        .await
        .unwrap();

}



