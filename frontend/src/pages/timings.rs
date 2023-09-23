use nq_logic::timestamp::Timestamp;
use yew::{prelude::*, platform};
use reqwest;
use crate::pages::background::*;

pub struct TimingComp {
    pub timestamps: Vec<Timestamp>
}

pub enum Msg {
    Refresh(Vec<Timestamp>),
    UpdateTable,
    Filter,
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

        let table = html! {
            <div class="hero">
            <div class="container buttons">
                <button class="button is-large is-fullwidth is-bold has-text-weight-bold"
                    onclick={move |_| link.send_message(Self::Message::Filter)}
                    href={"http://192.168.42.117:8080/api/timestamp/filter"}>
                    {"Filter"}
                </button>
                // <a class="button is-large is-fullwidth is-bold has-text-weight-bold"
                //         href={"http://192.168.42.117:8080/api/timestamp/filter">{"Filter"}
                // </a>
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



