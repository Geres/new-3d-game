//! Маленький виконавець: асинхронні сцени гри та відкладені події.
//! Усе йде в головному потоці: `tick` викликає вузол Main раз на кадр.
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

type Task = Pin<Box<dyn Future<Output = ()>>>;
thread_local! {
    static TASKS: RefCell<Vec<Task>> = const { RefCell::new(Vec::new()) };
    static NEW: RefCell<Vec<Task>> = const { RefCell::new(Vec::new()) };
    static EVENTS: RefCell<VecDeque<Box<dyn FnOnce()>>> = const { RefCell::new(VecDeque::new()) };
    static NOW: Cell<f64> = const { Cell::new(0.0) };
    static FAILED: Cell<bool> = const { Cell::new(false) };
    static FRAME: Cell<u64> = const { Cell::new(0) };
}

/// Запускає сцену; вона просувається щокадру.
pub fn spawn(f: impl Future<Output = ()> + 'static) {
    NEW.with(|t| t.borrow_mut().push(Box::pin(f)));
}

/// Відкладає дію до початку наступного кадру. Так обробники кнопок ніколи не перетинаються з логікою гри.
pub fn defer(f: impl FnOnce() + 'static) {
    EVENTS.with(|e| e.borrow_mut().push_back(Box::new(f)));
}

pub fn now() -> f64 {
    NOW.get()
}
/// Чи впала якась сцена від помилки.
pub fn failed() -> bool {
    FAILED.get()
}
pub fn frame() -> u64 {
    FRAME.get()
}

/// Зупиняє всі сцени (повернення до головного меню).
pub fn clear() {
    TASKS.with(|t| t.borrow_mut().clear());
    NEW.with(|t| t.borrow_mut().clear());
    EVENTS.with(|e| e.borrow_mut().clear());
}

pub fn tick(dt: f64) {
    NOW.set(NOW.get() + dt);
    FRAME.set(FRAME.get() + 1);
    while let Some(f) = EVENTS.with(|e| e.borrow_mut().pop_front()) {
        f();
    }
    let mut run = TASKS.with(|t| std::mem::take(&mut *t.borrow_mut()));
    let mut cx = Context::from_waker(Waker::noop());
    let mut keep = Vec::with_capacity(run.len());
    loop {
        for mut t in run {
            // помилка в одній сцені не повинна зупиняти решту гри
            match catch_unwind(AssertUnwindSafe(|| t.as_mut().poll(&mut cx).is_pending())) {
                Ok(true) => keep.push(t),
                Ok(false) => {}
                Err(_) => FAILED.set(true),
            }
        }
        run = NEW.with(|t| std::mem::take(&mut *t.borrow_mut()));
        if run.is_empty() {
            break;
        }
    }
    TASKS.with(|t| *t.borrow_mut() = keep);
}

struct Until<F: FnMut() -> bool>(F);
impl<F: FnMut() -> bool + Unpin> Future for Until<F> {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if (self.0)() { Poll::Ready(()) } else { Poll::Pending }
    }
}

/// Чекає, доки умова стане правдою.
pub async fn until(f: impl FnMut() -> bool + Unpin) {
    Until(f).await
}
pub async fn next_frame() {
    let f = frame();
    until(move || frame() > f).await
}
pub async fn frames(n: u64) {
    let f = frame() + n;
    until(move || frame() >= f).await
}
pub async fn sleep(sec: f64) {
    let t = now() + sec;
    until(move || now() >= t).await
}

/// Канал подій вікна: кнопки кладуть, сцена чекає.
pub struct Chan<T>(Rc<RefCell<VecDeque<T>>>);
impl<T> Clone for Chan<T> {
    fn clone(&self) -> Self {
        Chan(self.0.clone())
    }
}
impl<T: 'static> Chan<T> {
    pub fn new() -> Self {
        Chan(Rc::new(RefCell::new(VecDeque::new())))
    }
    pub fn send(&self, v: T) {
        self.0.borrow_mut().push_back(v);
    }
    pub fn try_recv(&self) -> Option<T> {
        self.0.borrow_mut().pop_front()
    }
    pub async fn recv(&self) -> T {
        let q = self.0.clone();
        until(move || !q.borrow().is_empty()).await;
        self.try_recv().unwrap()
    }
}
