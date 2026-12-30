#![doc = include_str!("../README.md")]

mod shared;
mod team;

use std::collections::VecDeque;
use std::hint;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;

use shared::{Panic, SharedWork};
pub use team::Team;
use team::{Given, OverOnDrop};

/// How soon a task runs, against the others of the pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Priority {
    /// Work that the frame being made waits for, such as a sky's environment: a free thread takes
    /// a frame task before any background task.
    Frame,
    /// Work that no frame waits for, such as loads and cooking. Background tasks never hold every
    /// thread of a pool that has more than one, so that a frame task always finds a thread.
    Background,
}

/// Runs `task` on a thread of the engine's pool, as soon as one is free for its priority: a frame
/// task before every background task queued, background tasks in the order they were given, on
/// every thread but one. The first call starts the pool's threads, [`threads`] of them, which live
/// as long as the process and wait for tasks while there are none.
///
/// A task must not wait for another task, which could be queued behind it; [`map`] waits, and
/// takes its own items while it does. A task that panics ends there, not its thread: the panic is
/// reported as any other, and whoever waits for the task's result hears of it as it arranges, as
/// [`map`] does.
///
/// # Panics
///
/// If the operating system cannot start the pool's threads.
pub fn run(priority: Priority, task: impl FnOnce() + Send + 'static) {
    pool().run(priority, Box::new(task));
}

/// `work(item)` for each of `items`, in order, computed by the threads of the engine's pool as tasks of
/// `priority`, and by the calling thread, which takes items too: called from a task of the pool, it
/// finishes even when no other thread is free. Each item is computed once, by whichever thread takes it
/// first.
///
/// `items` and `work` may borrow from the caller: `map` returns, or panics, only once no thread uses
/// them any more. To change an array on every core, its items are the array's blocks, as
/// `array.chunks_mut(256)` gives them, zipped with those of other arrays where the work needs several.
/// An item worth less than a few microseconds of work is best grouped with others into one. The size of
/// a block never follows [`threads`] where the result could: a simulation gives the same bits on any
/// count of them.
///
/// # Panics
///
/// If an item panics, once every item has been computed or has panicked: the panic of the first
/// item that panicked, again. If the operating system cannot start the pool's threads.
pub fn map<I, T, F>(priority: Priority, items: I, work: F) -> Vec<T>
where
    I: IntoIterator<Item: Send>,
    T: Send,
    F: Fn(I::Item) -> T + Sync,
{
    pool().map(priority, items, work)
}

/// `work(team)`, on the calling thread, with up to `threads − 1` threads of the engine's pool beside it, which stay awake until it
/// returns: what `work` gives to the [`Team`] reaches them in less than a microsecond, where [`map`] wakes threads
/// that sleep, in some 5 µs. For a work of a few milliseconds at most, cut in many short stages: a
/// thread that waits for the next one keeps its core.
///
/// The threads come as they are free, as tasks of `priority`: the work never waits for one, and is done by those that are there. With
/// `threads` at 1, or at 0, the calling thread is alone.
///
/// # Panics
///
/// If `work` panics, once no thread of the pool follows it any more. If the operating system cannot start the pool's
/// threads.
pub fn team<T>(priority: Priority, threads: usize, work: impl FnOnce(&Team) -> T) -> T {
    pool().team(priority, threads, work)
}

/// How many threads the engine's pool has: the machine's logical cores but one, at least one,
/// since a core stays for the main thread (ADR-0107).
///
/// # Panics
///
/// If the operating system cannot start the pool's threads, which the first call of this
/// crate's functions starts.
pub fn threads() -> usize {
    pool().threads
}

/// A task: work that a thread of a pool runs once.
type Task = Box<dyn FnOnce() + Send>;

/// What waits in a queue of a pool.
enum Queued {
    Task(Task),
    /// The work of a [`map`] under way, which any count of threads joins. It leaves the queue once its
    /// items are all taken, or with the call at the latest.
    Shared(Arc<SharedWork>),
}

/// Locks what no code that panics holds locked, or that a panic leaves whole.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The engine's pool, started by the first task.
fn pool() -> &'static Pool {
    static POOL: OnceLock<Arc<Pool>> = OnceLock::new();
    POOL.get_or_init(|| {
        let cores = thread::available_parallelism().map_or(1, usize::from);
        Pool::start(cores.saturating_sub(1).max(1))
    })
}

/// Threads that run tasks, and the tasks waiting for them.
struct Pool {
    queues: Mutex<Queues>,
    /// Told when a task is queued, or when a background task ends.
    ready: Condvar,
    threads: usize,
    /// The most threads that run background tasks at once.
    background_threads: usize,
}

/// The tasks waiting for a thread, by priority, in the order they were given.
#[derive(Default)]
struct Queues {
    frame: VecDeque<Queued>,
    background: VecDeque<Queued>,
    /// How many background tasks are running.
    running_background: usize,
}

impl Queues {
    fn of(&mut self, priority: Priority) -> &mut VecDeque<Queued> {
        match priority {
            Priority::Frame => &mut self.frame,
            Priority::Background => &mut self.background,
        }
    }
}

/// The next of `queue` to run. Shared work stays there for other threads while it has items.
fn next(queue: &mut VecDeque<Queued>) -> Option<Queued> {
    loop {
        match queue.pop_front()? {
            Queued::Shared(work) if !work.has_items() => {}
            Queued::Shared(work) => {
                queue.push_front(Queued::Shared(Arc::clone(&work)));
                return Some(Queued::Shared(work));
            }
            task @ Queued::Task(_) => return Some(task),
        }
    }
}

impl Pool {
    /// Starts a pool of `threads` threads, at least one.
    fn start(threads: usize) -> Arc<Self> {
        let threads = threads.max(1);
        let pool = Arc::new(Self {
            queues: Mutex::default(),
            ready: Condvar::new(),
            threads,
            // One thread stays for frame tasks when there are two or more.
            background_threads: if threads > 1 { threads - 1 } else { 1 },
        });
        for index in 0..threads {
            let pool = Arc::clone(&pool);
            thread::Builder::new()
                .name(format!("slime-tasks {index}"))
                .spawn(move || pool.work())
                .expect("the operating system starts the pool's threads");
        }
        pool
    }

    fn run(&self, priority: Priority, task: Task) {
        lock(&self.queues)
            .of(priority)
            .push_back(Queued::Task(task));
        self.ready.notify_one();
    }

    /// Runs the tasks queued, a frame task first, for as long as the process lives.
    fn work(&self) {
        let mut queues = lock(&self.queues);
        loop {
            let (task, background) = if let Some(task) = next(&mut queues.frame) {
                (task, false)
            } else if queues.running_background < self.background_threads
                && let Some(task) = next(&mut queues.background)
            {
                queues.running_background += 1;
                (task, true)
            } else {
                queues = self
                    .ready
                    .wait(queues)
                    .unwrap_or_else(PoisonError::into_inner);
                continue;
            };
            drop(queues);
            match task {
                // A task that panics ends there, not its thread; the panic hook has reported it.
                Queued::Task(task) => {
                    if let Err(panic) = panic::catch_unwind(AssertUnwindSafe(task)) {
                        shared::discard(panic);
                    }
                }
                Queued::Shared(work) => work.help(),
            }
            queues = lock(&self.queues);
            if background {
                queues.running_background -= 1;
                // A thread that waited while background tasks held their share takes the next.
                if !queues.background.is_empty() {
                    self.ready.notify_one();
                }
            }
        }
    }

    fn map<I, T, F>(&self, priority: Priority, items: I, work: F) -> Vec<T>
    where
        I: IntoIterator<Item: Send>,
        T: Send,
        F: Fn(I::Item) -> T + Sync,
    {
        compute(items, work, |count, item| {
            // Taken out of the queue however this ends.
            let _taken_out = TakeOutOnDrop(self, priority);
            shared::share(count, item, |shared| {
                // The calling thread takes items too: one helper fewer.
                self.offer(priority, shared, count.saturating_sub(1));
            })
        })
    }

    fn team<T>(&self, priority: Priority, threads: usize, work: impl FnOnce(&Team) -> T) -> T {
        let helpers = threads.saturating_sub(1).min(self.threads);
        let given = Given::default();
        let _taken_out = TakeOutOnDrop(self, priority);
        let mut result = None;
        // The items of this work are the threads that follow; the calling thread takes, once the team is
        // over, those that nobody took, which end at once.
        let done = shared::share(helpers, &|_| given.follow(), |shared| {
            let _over = OverOnDrop(&given);
            self.offer(priority, shared, helpers);
            result = Some(work(&Team::new(&given, helpers)));
        });
        if let Err(panic) = done {
            panic::resume_unwind(panic);
        }
        result.expect("the work ran")
    }

    /// Queues shared work, for so many threads at most.
    fn offer(&self, priority: Priority, shared: &Arc<SharedWork>, helpers: usize) {
        let helpers = helpers.min(self.threads);
        if helpers > 0 {
            lock(&self.queues)
                .of(priority)
                .push_back(Queued::Shared(Arc::clone(shared)));
        }
        for _ in 0..helpers {
            self.ready.notify_one();
        }
    }
}

/// Takes out of a queue, as it is dropped, the shared work whose items are all taken: what no thread took leaves it with the call that
/// put it there.
struct TakeOutOnDrop<'a>(&'a Pool, Priority);

impl Drop for TakeOutOnDrop<'_> {
    fn drop(&mut self) {
        lock(&self.0.queues)
            .of(self.1)
            .retain(|queued| !matches!(queued, Queued::Shared(work) if !work.has_items()));
    }
}

/// `work(item)` for each of `items`, in order: `share` has each index below a count done once, by any thread.
fn compute<I, T, F>(
    items: I,
    work: F,
    share: impl FnOnce(usize, &(dyn Fn(usize) + Sync)) -> Result<(), Panic>,
) -> Vec<T>
where
    I: IntoIterator<Item: Send>,
    T: Send,
    F: Fn(I::Item) -> T + Sync,
{
    // A place for each item and for each result: a lock that no thread waits for, since one thread
    // alone takes an index.
    let items: Vec<_> = items
        .into_iter()
        .map(|item| Mutex::new(Some(item)))
        .collect();
    let results: Vec<_> = items.iter().map(|_| Mutex::new(None)).collect();
    let done = share(items.len(), &|index| {
        let item = lock(&items[index]).take();
        let result = work(item.expect("an item is taken once"));
        *lock(&results[index]) = Some(result);
    });
    if let Err(panic) = done {
        panic::resume_unwind(panic);
    }
    results
        .into_iter()
        .map(|result| {
            let result = result.into_inner().unwrap_or_else(PoisonError::into_inner);
            result.expect("every item is computed")
        })
        .collect()
}

/// How a thread waits for what comes within microseconds: awake first, then letting any other thread have its core.
#[derive(Default)]
struct Patience {
    waited: u32,
}

impl Patience {
    /// How many times it looks again at once, some microseconds in all.
    const AWAKE: u32 = 200;

    /// Whether what is waited for may still come sooner than a thread falls asleep and wakes.
    fn lasts(&self) -> bool {
        self.waited < Self::AWAKE
    }

    fn wait(&mut self) {
        if self.lasts() {
            self.waited += 1;
            hint::spin_loop();
        } else {
            thread::yield_now();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::time::Duration;

    use super::*;

    /// How long a test waits for what should come at once, before it says it did not.
    const PATIENCE: Duration = Duration::from_secs(10);

    #[test]
    fn a_frame_task_finds_a_thread_while_background_tasks_fill_the_pool() {
        let pool = Pool::start(3);
        // More background tasks than the pool has threads, each waiting for the test: they hold
        // every thread but one.
        let release = Arc::new(Barrier::new(3));
        let (start, started) = mpsc::channel();
        for _ in 0..4 {
            let (release, start) = (Arc::clone(&release), start.clone());
            pool.run(
                Priority::Background,
                Box::new(move || {
                    start.send(()).expect("the test waits");
                    release.wait();
                }),
            );
        }
        for _ in 0..2 {
            assert!(
                started.recv_timeout(PATIENCE).is_ok(),
                "background tasks take every thread but one"
            );
        }
        let (ran, frame_ran) = mpsc::channel();
        pool.run(
            Priority::Frame,
            Box::new(move || ran.send(()).expect("the test waits")),
        );
        assert!(
            frame_ran.recv_timeout(PATIENCE).is_ok(),
            "the frame task ran while background tasks waited"
        );
        // The background tasks that held their share end; the others then run, and end too.
        release.wait();
        release.wait();
    }

    #[test]
    fn a_free_thread_takes_a_frame_task_before_every_background_task() {
        let pool = Pool::start(2);
        // Both threads held by frame tasks while tasks of both priorities are queued, then one
        // thread let go: it takes the tasks one after another, the frame task first.
        let holds = [Arc::new(Barrier::new(2)), Arc::new(Barrier::new(2))];
        let (held, holding) = mpsc::channel();
        for hold in &holds {
            let (hold, held) = (Arc::clone(hold), held.clone());
            pool.run(
                Priority::Frame,
                Box::new(move || {
                    held.send(()).expect("the test waits");
                    hold.wait();
                }),
            );
        }
        for _ in &holds {
            holding
                .recv_timeout(PATIENCE)
                .expect("both threads are held");
        }
        let (order, ran) = mpsc::channel();
        for (priority, name) in [
            (Priority::Background, "background 1"),
            (Priority::Background, "background 2"),
            (Priority::Frame, "frame"),
        ] {
            let order = order.clone();
            pool.run(
                priority,
                Box::new(move || order.send(name).expect("the test waits")),
            );
        }
        holds[0].wait();
        let names: Vec<&str> = (0..3)
            .map(|_| ran.recv_timeout(PATIENCE).expect("a task ran"))
            .collect();
        assert_eq!(names, ["frame", "background 1", "background 2"]);
        holds[1].wait();
    }

    #[test]
    fn a_task_that_panics_leaves_its_thread_to_the_next() {
        let pool = Pool::start(1);
        pool.run(Priority::Background, Box::new(|| panic!("a task's panic")));
        let (ran, after) = mpsc::channel();
        pool.run(
            Priority::Background,
            Box::new(move || ran.send(()).expect("the test waits")),
        );
        assert!(after.recv_timeout(PATIENCE).is_ok());
    }

    #[test]
    fn map_gives_each_item_in_order_and_finishes_inside_a_task_of_a_busy_pool() {
        let pool = Pool::start(2);
        let squares = pool.map(Priority::Frame, 0..100, |index| index * index);
        assert_eq!(
            squares,
            (0..100).map(|index| index * index).collect::<Vec<_>>()
        );
        assert!(pool.map(Priority::Frame, 0..0, |index| index).is_empty());
        // Inside a task, with the pool's other thread held: the task takes every item itself.
        let hold = Arc::new(Barrier::new(2));
        {
            let hold = Arc::clone(&hold);
            pool.run(
                Priority::Frame,
                Box::new(move || {
                    hold.wait();
                }),
            );
        }
        let (sums, summed) = mpsc::channel();
        let inner = Arc::clone(&pool);
        pool.run(
            Priority::Frame,
            Box::new(move || {
                let values = inner.map(Priority::Background, 0..10, |index| index + 1);
                sums.send(values.iter().sum::<usize>())
                    .expect("the test waits");
            }),
        );
        assert_eq!(summed.recv_timeout(PATIENCE), Ok(55));
        hold.wait();
    }

    #[test]
    fn map_reads_and_writes_what_its_caller_only_lends() {
        let pool = Pool::start(3);
        let steps = [1.0, 2.0, 3.0];
        let mut places = vec![0.0; 130];
        let mut turns = vec![0_usize; 130];
        for _ in 0..5 {
            // Two arrays cut in the same blocks, each written by one item alone.
            let blocks = places.chunks_mut(16).zip(turns.chunks_mut(16)).enumerate();
            let lengths = pool.map(Priority::Frame, blocks, |(index, (places, turns))| {
                for (place, turn) in places.iter_mut().zip(turns.iter_mut()) {
                    *place += steps[index % steps.len()];
                    *turn += 1;
                }
                places.len()
            });
            assert_eq!(lengths.iter().sum::<usize>(), 130);
        }
        for (index, (place, turn)) in places.iter().zip(&turns).enumerate() {
            assert_eq!(*place, 5.0 * steps[index / 16 % steps.len()]);
            assert_eq!(*turn, 5);
        }
    }

    #[test]
    fn map_returns_only_once_no_thread_uses_what_it_borrows_even_after_a_panic() {
        let pool = Pool::start(1);
        let both = Barrier::new(2);
        let caller = thread::current().id();
        let written = AtomicUsize::new(0);
        // The calling thread's item panics at once, while a thread of the pool still holds the other.
        let result = panic::catch_unwind(AssertUnwindSafe(|| {
            pool.map(Priority::Frame, 0..2, |_| {
                both.wait();
                assert!(thread::current().id() != caller, "the caller's item panics");
                thread::sleep(Duration::from_millis(50));
                written.store(1, Ordering::Relaxed);
            })
        }));
        assert!(result.is_err());
        assert_eq!(written.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn map_leaves_nothing_in_the_queue_of_a_pool_whose_threads_are_all_held() {
        let pool = Pool::start(1);
        let hold = Arc::new(Barrier::new(2));
        let held = Arc::clone(&hold);
        pool.run(
            Priority::Frame,
            Box::new(move || {
                held.wait();
                held.wait();
            }),
        );
        hold.wait();
        for priority in [Priority::Frame, Priority::Background] {
            for _ in 0..10 {
                pool.map(priority, 0..4, |_| ());
            }
        }
        let queues = lock(&pool.queues);
        assert_eq!((queues.frame.len(), queues.background.len()), (0, 0));
        drop(queues);
        hold.wait();
    }

    #[test]
    fn map_drops_each_item_and_each_result_once() {
        let pool = Pool::start(2);
        let counted = Arc::new(());
        let items = vec![Arc::clone(&counted); 20];
        let results = pool.map(Priority::Frame, items, |item| item);
        assert_eq!(Arc::strong_count(&counted), 21);
        let result = panic::catch_unwind(AssertUnwindSafe(|| {
            pool.map(
                Priority::Frame,
                results.iter().enumerate(),
                |(index, item)| {
                    assert!(index % 2 == 0, "every second item panics");
                    Arc::clone(item)
                },
            )
        }));
        assert!(result.is_err());
        drop(results);
        assert_eq!(Arc::strong_count(&counted), 1);
    }

    #[test]
    fn a_map_inside_a_map_borrows_from_both() {
        let pool = Pool::start(3);
        let mut table = vec![vec![0; 50]; 10];
        pool.map(
            Priority::Frame,
            table.iter_mut().enumerate(),
            |(row, cells)| {
                pool.map(Priority::Frame, cells.chunks_mut(7), |cells| {
                    cells.fill(row)
                });
            },
        );
        for (row, cells) in table.iter().enumerate() {
            assert!(cells.iter().all(|&cell| cell == row));
        }
    }

    /// Counts itself in `arrived`, then says whether `count` have come in time.
    fn meet(arrived: &(Mutex<usize>, Condvar), count: usize) -> bool {
        let mut here = lock(&arrived.0);
        *here += 1;
        arrived.1.notify_all();
        let wait = arrived
            .1
            .wait_timeout_while(here, PATIENCE, |here| *here < count);
        !wait.unwrap().1.timed_out()
    }

    #[test]
    fn every_sleeping_thread_of_the_pool_joins_a_map() {
        let pool = Pool::start(3);
        // Long enough for the pool's threads to be asleep.
        thread::sleep(Duration::from_millis(20));
        let arrived = Default::default();
        // Each item waits for the three others, so that four threads hold one at once.
        let met = pool.map(Priority::Frame, 0..4, |_| meet(&arrived, 4));
        assert_eq!(met, [true; 4]);
    }

    #[test]
    fn a_map_that_ends_leaves_the_others_in_the_queue() {
        let pool = Pool::start(1);
        let hold = Arc::new(Barrier::new(2));
        let held = Arc::clone(&hold);
        pool.run(
            Priority::Frame,
            Box::new(move || {
                held.wait();
            }),
        );
        let arrived = Default::default();
        let met = pool.map(Priority::Frame, 0..2, |index| {
            // The calling thread's: it alone takes items until the pool's is let go.
            if index == 0 {
                // Ends while the pool's one thread is held, so that the outer map waits in the queue.
                pool.map(Priority::Frame, 0..2, |_| ());
                hold.wait();
            }
            meet(&arrived, 2)
        });
        assert_eq!(met, [true; 2]);
    }

    #[test]
    fn a_background_map_leaves_a_thread_of_the_pool_free() {
        let pool = Pool::start(3);
        let caller = thread::current().id();
        let (inside, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        pool.map(Priority::Background, 0..60, |_| {
            let of_the_pool = usize::from(thread::current().id() != caller);
            let now = inside.fetch_add(of_the_pool, Ordering::Relaxed) + of_the_pool;
            most.fetch_max(now, Ordering::Relaxed);
            thread::sleep(Duration::from_millis(1));
            inside.fetch_sub(of_the_pool, Ordering::Relaxed);
        });
        assert!(most.load(Ordering::Relaxed) <= 2);
    }

    /// What a panic gives, which panics in turn as it is dropped.
    struct PanicsAgain;

    impl Drop for PanicsAgain {
        fn drop(&mut self) {
            panic!("a panic's own panic");
        }
    }

    #[test]
    fn what_a_panic_gives_may_panic_as_it_is_dropped() {
        let pool = Pool::start(1);
        let result = panic::catch_unwind(AssertUnwindSafe(|| {
            pool.map(Priority::Frame, 0..4, |index| match index {
                1 => panic!("item 1 panics"),
                3 => panic::panic_any(PanicsAgain),
                _ => (),
            })
        }));
        let panic = result.expect_err("the panic of item 1 comes back");
        assert_eq!(panic.downcast_ref::<&str>(), Some(&"item 1 panics"));
        // A task's leaves its thread to the next.
        pool.run(
            Priority::Background,
            Box::new(|| panic::panic_any(PanicsAgain)),
        );
        let (ran, after) = mpsc::channel();
        pool.run(
            Priority::Background,
            Box::new(move || ran.send(()).expect("the test waits")),
        );
        assert!(after.recv_timeout(PATIENCE).is_ok());
    }

    #[test]
    fn map_panics_again_with_the_panic_of_an_item_once_every_item_is_done() {
        let pool = Pool::start(2);
        let done = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&done);
        let result = panic::catch_unwind(AssertUnwindSafe(|| {
            pool.map(Priority::Frame, 0..8, move |index| {
                assert!(index != 3 && index != 5, "item {index} panics");
                counted.fetch_add(1, Ordering::Relaxed);
            })
        }));
        let panic = result.expect_err("the panic of item 3 comes back");
        assert_eq!(
            panic.downcast_ref::<String>().map(String::as_str),
            Some("item 3 panics")
        );
        assert_eq!(done.load(Ordering::Relaxed), 6, "the others were computed");
    }

    #[test]
    fn the_engine_s_pool_keeps_a_core_for_the_main_thread() {
        let cores = thread::available_parallelism().map_or(1, usize::from);
        assert_eq!(threads(), cores.saturating_sub(1).max(1));
        let values = map(Priority::Frame, 0..4, |index| index * 2);
        assert_eq!(values, [0, 2, 4, 6]);
        let (ran, after) = mpsc::channel();
        run(Priority::Background, move || {
            ran.send(()).expect("the test waits")
        });
        assert!(after.recv_timeout(PATIENCE).is_ok());
    }

    #[test]
    fn a_team_s_works_follow_each_other_and_write_what_they_borrow() {
        let pool = Pool::start(3);
        for threads in 0..6 {
            let mut numbers = vec![0_usize; 100];
            let sum = pool.team(Priority::Frame, threads, |team| {
                for _ in 0..4 {
                    team.map(numbers.chunks_mut(9), |numbers| {
                        numbers.iter_mut().for_each(|number| *number += 1);
                    });
                }
                team.map(numbers.chunks(9), |numbers| numbers.iter().sum::<usize>())
            });
            assert_eq!(sum.iter().sum::<usize>(), 400, "{threads} threads");
        }
        let queues = lock(&pool.queues);
        assert_eq!(queues.frame.len(), 0);
    }

    #[test]
    fn a_round_begins_once_the_one_before_it_is_done() {
        let pool = Pool::start(3);
        // Each cell of a round is written from its neighbours of the round before, without any lock.
        let counts = [7, 1, 0, 7, 3, 7];
        for threads in [1, 2, 4] {
            let cells: Vec<Vec<AtomicUsize>> = counts
                .iter()
                .map(|&count| (0..count).map(|_| AtomicUsize::new(0)).collect())
                .collect();
            let total = |round: usize| {
                let cells = cells[round].iter();
                cells.map(|cell| cell.load(Ordering::Relaxed)).sum()
            };
            pool.team(Priority::Frame, threads, |team| {
                team.rounds(&counts, |round, item| {
                    let before = if round == 0 { 1 } else { total(round - 1) };
                    cells[round][item].store(before + 1, Ordering::Relaxed);
                });
            });
            let totals: Vec<usize> = (0..counts.len()).map(total).collect();
            assert_eq!(totals, [14, 15, 0, 7, 24, 175], "{threads} threads");
        }
    }

    #[test]
    fn every_thread_of_a_team_takes_part_in_a_round() {
        let pool = Pool::start(3);
        let arrived = Default::default();
        let met = AtomicUsize::new(0);
        pool.team(Priority::Frame, 4, |team| {
            team.rounds(&[1, 4], |round, _| {
                if round == 1 && meet(&arrived, 4) {
                    met.fetch_add(1, Ordering::Relaxed);
                }
            });
        });
        assert_eq!(met.load(Ordering::Relaxed), 4);
    }

    #[test]
    fn a_team_is_no_larger_than_asked() {
        let pool = Pool::start(3);
        let (inside, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        pool.team(Priority::Frame, 2, |team| {
            team.map(0..20, |_| {
                let now = inside.fetch_add(1, Ordering::Relaxed) + 1;
                most.fetch_max(now, Ordering::Relaxed);
                thread::sleep(Duration::from_millis(1));
                inside.fetch_sub(1, Ordering::Relaxed);
            });
        });
        assert!(most.load(Ordering::Relaxed) <= 2);
    }

    #[test]
    fn a_team_works_alone_while_the_pool_s_threads_are_held() {
        let pool = Pool::start(1);
        let hold = Arc::new(Barrier::new(2));
        let held = Arc::clone(&hold);
        pool.run(
            Priority::Frame,
            Box::new(move || {
                held.wait();
                held.wait();
            }),
        );
        hold.wait();
        let done = AtomicUsize::new(0);
        pool.team(Priority::Frame, 2, |team| {
            team.rounds(&[5, 5], |_, _| {
                done.fetch_add(1, Ordering::Relaxed);
            });
        });
        assert_eq!(done.load(Ordering::Relaxed), 10);
        assert_eq!(lock(&pool.queues).frame.len(), 0);
        hold.wait();
    }

    #[test]
    fn a_panic_in_a_team_comes_back_and_leaves_its_threads_to_the_next() {
        let pool = Pool::start(2);
        let panics = |work: &dyn Fn(&Team)| {
            let result = panic::catch_unwind(AssertUnwindSafe(|| {
                pool.team(Priority::Frame, 3, work);
            }));
            *result
                .expect_err("the panic comes back")
                .downcast::<&str>()
                .unwrap()
        };
        assert_eq!(panics(&|_| panic!("the work's")), "the work's");
        let of_an_item = panics(&|team| {
            team.map(0..5, |item| {
                if item == 3 {
                    panic!("an item's");
                }
            });
        });
        assert_eq!(of_an_item, "an item's");
        let of_a_round = panics(&|team| {
            team.rounds(&[4, 4, 4], |round, item| {
                if (round, item) == (1, 2) {
                    panic!("a round's");
                }
                assert!(round < 2, "the round before it was not done");
            });
        });
        assert_eq!(of_a_round, "a round's");
        let sum: usize = pool
            .team(Priority::Frame, 3, |team| team.map(0..4, |item| item))
            .iter()
            .sum();
        assert_eq!(sum, 6);
        assert_eq!(lock(&pool.queues).frame.len(), 0);
    }
}
