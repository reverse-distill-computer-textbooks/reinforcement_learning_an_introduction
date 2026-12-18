fn compare(reward: i32, successor: Option<([i32; 3], usize)>) -> (f64, f64) {
    let r = f64::from(reward);
    match successor {
        None => (r, r),
        Some((values, action)) => {
            let best = values.into_iter().max().expect("three actions");
            (r + 0.5 * f64::from(values[action]), r + 0.5 * f64::from(best))
        }
    }
}

fn self_test() -> usize {
    let mut count = 0;
    for r in -3..=3 {
        for a in -3..=3 {
            for b in -3..=3 {
                for c in -3..=3 {
                    for action in 0..3 {
                        for terminal in [false, true] {
                            let values = [a, b, c];
                            let (s, q) = compare(r, (!terminal).then_some((values, action)));
                            if terminal {
                                assert_eq!((s, q), (f64::from(r), f64::from(r)));
                            } else {
                                let options = values.map(|v| f64::from(2 * r + v));
                                assert_eq!(2.0 * s, options[action]);
                                assert!(options.contains(&(2.0 * q)));
                                assert!(options.iter().all(|&x| 2.0 * q >= x));
                            }
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(compare(-2, None), (-2.0, -2.0));
    count
}

fn main() {
    println!("Verified {} fixtures, plus a missing terminal successor.", self_test());
    for terminal in [false, true] {
        let (s, q) = compare(-1, (!terminal).then_some(([6, -2, 2], 1)));
        println!("terminal={} SARSA={s:.1} Q-learning={q:.1}", u8::from(terminal));
    }
}
