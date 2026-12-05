#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::select::{Either, select};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use microbit_bsp::{display::LedMatrix, embassy_nrf::gpio::Output, embassy_time::Duration, *};
use {defmt_rtt as _, panic_probe as _};

static MESSAGE: &[&str] = &[
    "Merry Christmas",
    "Feliz Navidad",
    "Frohe Weihnachten",
    "Joyeux Noel",
];
const DUR_PER_CHAR: Duration = Duration::from_millis(10_000 / 13);

#[derive(Default, PartialEq, Eq)]
enum State {
    Run,
    #[default]
    Stop,
}

impl State {
    fn set_stop(&mut self) {
        *self = Self::Stop;
    }
}

static STATE_SIGNAL: Signal<CriticalSectionRawMutex, State> = Signal::new();

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let board = Microbit::default();

    let display = board.display;
    spawner.spawn(display_message(display)).unwrap();

    let mut run_btn = board.btn_b;
    let mut stop_btn = board.btn_a;

    loop {
        match select(run_btn.wait_for_low(), stop_btn.wait_for_low()).await {
            Either::First(_) => STATE_SIGNAL.signal(State::Run),
            Either::Second(_) => STATE_SIGNAL.signal(State::Stop),
        }
    }
}

#[embassy_executor::task]
pub async fn display_message(mut disp: LedMatrix<Output<'static>, 5, 5>) {
    disp.set_brightness(display::Brightness::MAX);
    let mut state = State::default();

    loop {
        match state {
            State::Run => {
                for msg in MESSAGE {
                    let dur_msg = DUR_PER_CHAR * (msg.len() as u32);
                    disp.scroll_with_speed(msg, dur_msg).await;
                    // check the signal
                    if let Some(new_state) = STATE_SIGNAL.try_take()
                        && new_state == State::Stop
                    {
                        state.set_stop();
                        break;
                    }
                }
            }
            State::Stop => {
                state = STATE_SIGNAL.wait().await;
            }
        }
    }
}
