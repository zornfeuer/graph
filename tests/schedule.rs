use graph::{Data, Embedded, Separate, algorithms::Cycle, schedule::*};

#[test]
fn project() {
    let mut s = Scheduler::<Separate<Task, ()>>::default();
    assert_eq!(s.plan().unwrap().makespan, 0);
    assert!(s.limited(2).unwrap().is_empty());
    assert_eq!(s.limited(0), Err(PlanError::NoWorkers));
    let a = s.add_task("x", 3);
    let b = s.add_task("x", 5);
    let c = s.add_task("c", 2);
    let d = s.add_task("d", 0);
    for (u, v) in [(a, c), (a, c), (b, c), (c, d)] {
        s.depend(u, v).unwrap()
    }
    let p = s.plan().unwrap();
    assert_eq!(p.critical, [b, c, d]);
    assert_eq!(p.makespan, 7);
    assert_eq!(
        p.times[c.index()],
        Time {
            start: 5,
            finish: 7
        }
    );
    s.rename(a, "new").unwrap();
    assert_eq!(s.graph().get(a).unwrap().name, "new");
    assert_eq!(p, s.plan().unwrap());
    assert_eq!(s.limited(1).unwrap().last().unwrap().time.finish, 10);
    assert_eq!(s.limited(2).unwrap().last().unwrap().time.finish, 7);
    s.depend(d, b).unwrap();
    assert!(s.has_cycle());
    assert_eq!(s.plan(), Err(PlanError::Cycle(Cycle)));
    assert_eq!(s.limited(1), Err(PlanError::Cycle(Cycle)));
}

#[test]
fn simultaneous() {
    let mut s = Scheduler::<Embedded<Task, ()>>::default();
    let a = s.add_task("a", 1);
    let b = s.add_task("b", 1);
    let c = s.add_task("c", u64::MAX);
    s.depend(a, c).unwrap();
    s.depend(b, c).unwrap();
    assert_eq!(s.limited(2), Err(PlanError::Overflow));
    assert_eq!(s.plan(), Err(PlanError::Overflow));
}
