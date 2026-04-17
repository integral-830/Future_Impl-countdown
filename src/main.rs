use core::{
    clone::Clone,
    option::Option::Some,
    task::{Poll, Waker},
};
use std::{
    sync::{Arc, Mutex},
    thread,
};

#[derive(Debug)]
struct Countdown {
    completed: Arc<Mutex<bool>>,
    waker: Arc<Mutex<Option<Waker>>>,
    count: u32,
    started: bool,
}

impl Countdown {
    fn new(count_from: u32) -> Self {
        Countdown {
            completed: Arc::new(Mutex::new(false)),
            waker: Arc::new(Mutex::new(None)),
            count: count_from,
            started: false,
        }
    }
}

impl Future for Countdown {
    type Output = ();

    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        if *self.completed.lock().unwrap() {
            print!("Countdown Completed!");
            return Poll::Ready(());
        }

        *self.waker.lock().unwrap() = Some(cx.waker().clone());

        if !self.started {
            self.started = true;
            let waker = Arc::clone(&self.waker);
            let completed = Arc::clone(&self.completed);
            let mut count = self.count;

            thread::spawn(move || {
                while count > 0 {
                    println!("{}", count);
                    count -= 1;

                    if let Some(w) = waker.lock().unwrap().as_ref() {
                        w.clone().wake();
                    }

                    thread::sleep(std::time::Duration::from_millis(500));
                }

                *completed.lock().unwrap() = true;

                if let Some(w) = waker.lock().unwrap().take() {
                    w.wake();
                }
            });
        }

        if *self.completed.lock().unwrap() {
            print!("Countdown Completed!");
            return Poll::Ready(());
        }
        Poll::Pending
    }
}
#[tokio::main]
async fn main() {
    let countdown = Countdown::new(20);
    countdown.await;
}
