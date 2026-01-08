use std::{fmt::Debug, result};

/// Значения времени игры
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd, Eq, Ord)]
struct Tick(u128);

impl std::ops::Sub for Tick {
    type Output = TickInterval;

    fn sub(self, other: Tick) -> TickInterval {
        TickInterval(self.0 - other.0)
    }
}

/// Значения интервала между тиками
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd, Eq, Ord)]
struct TickInterval(u128);

impl std::ops::Div for TickInterval {
    type Output = u128;

    fn div(self, other: TickInterval) -> u128 {
        self.0 / other.0
    }
}

/// Структура всей игры
struct Game<M, Q, F>
where
    M: Manager,
    Q: Queue,
    F: Factory,
{
    manager: M,
    queue: Q,
    factory: F,
    current_tick: Tick,
}

/// Трейт для всех обработчиков событий, создание событий, просмотр, выполнение, генерация новых событий
trait Manager<E> {
    fn view(&self, offset: usize, limit: usize) -> Vec<E>;
    fn add(&mut self, event: E);
    fn next(&mut self) -> Option<E>;
    fn update(&mut self);
}

/// Трейт для всех очередей объектов на фабрику
trait Queue<O> {
    fn view(&self) -> Vec<O>;
    fn add(&mut self, object: O);
    fn next(&mut self) -> Option<O>;
    fn update(&mut self);

    fn count(&self) -> usize;
}

/// Трейт для всех фабрик
trait Factory<O> {
    fn view(&self) -> Vec<O>;
    fn add(&mut self, object: O);
    fn update(&mut self);
}

/// Трейт для всех объектов
trait Object {
    fn get_born_tick(&self) -> Tick;
    fn is_alive(&self) -> bool;
}

/// Трейт для всех событий
trait Event: Clone + Debug {
    fn get_tick(&self) -> Tick;
}

/// Простой объект - мяч, требует времени для работы
struct Ball {
    born_tick: Tick,
    alive: bool,
    work_time: TickInterval,
}

impl Object for Ball {
    fn get_born_tick(&self) -> Tick {
        self.born_tick
    }

    fn is_alive(&self) -> bool {
        self.alive
    }
}

impl Ball {
    fn new(born_tick: Tick, work_time: TickInterval) -> Self {
        Self {
            born_tick,
            alive: true,
            work_time,
        }
    }
}

/// Событие спавна мяча
#[derive(Debug, Clone)]
struct BallSpawnEvent {
    tick: Tick,
    ball_work_time: TickInterval,
}

impl Event for BallSpawnEvent {
    fn get_tick(&self) -> Tick {
        self.tick
    }
}

impl BallSpawnEvent {
    fn new(tick: Tick, ball_work_time: TickInterval) -> Self {
        Self { tick, ball_work_time }
    }
}

/// Простой менеджер событий, хранит статичные события, бессконечно каждые Y тиков спавнит мяч
struct SimpleManager<E: Event> {
    events: Vec<E>,
    static_events: Vec<E>,
    spawn_interval: TickInterval,
    current_tick: Tick,
}

impl<E: Event> Manager<E> for SimpleManager<E> {
    fn view(&self, offset: usize, limit: usize) -> Vec<E> {
        self.events[offset..(offset + limit).min(self.events.len())].to_vec()
    }

    fn add(&mut self, insert_event: E) {
        self.static_events.push(insert_event);
        self.static_events.sort_by_key(|e| e.get_tick());
        self.update();
    }

    fn next(&mut self) -> Option<E> {
        if !self.events.is_empty() {
            let return_event = self.events.remove(0);
            self.update();
            Some(return_event)
        } else {
            None
        }
    }

    fn update(&mut self) {
        self.events.clear();
        let mut sim_tick = self.current_tick;
        for static_event in &self.static_events {
            for i in 0..((static_event.get_tick() - sim_tick) / self.spawn_interval) {
                self.events.push(BallSpawnEvent::new(, ball_work_time));
            }
        }
    }
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
