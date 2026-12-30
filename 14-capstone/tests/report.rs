use alloc_count::measure;
use capstone::{report, sample, solution};

fn yours(input: &[u8]) -> String {
    report(input).unwrap()
}

fn reference(input: &[u8]) -> String {
    solution::report(input).unwrap()
}

#[test]
fn known_results() {
    let cases: &[(&[u8], &str)] = &[
        (b"", ""),
        (b"2026-12-30,b,PAID,5\n2026-12-30,a,PAID,7\n2026-12-30,b,PAID,1", "a: 7\nb: 6\n"),
        (b"  2026-12-30,a,PAID,7 \r\n", "a: 7\n"),
        (b"2026-12-30,a,PENDING,7\n2026-12-30,a,paid,7\n", ""),
        (b"x,a,PAID,7\n1,A,PAID,7\n1,a,PAID,+7\n1,a,PAID,-7\n1,a,PAID,\n,a,PAID,7\n1,,PAID,7\n1,a,PAID\n1,a,PAID,7,8\n", ""),
        (b"1,a,PAID,18446744073709551615\n1,a,PAID,18446744073709551615\n", "a: 36893488147419103230\n"),
        (b"1,a,PAID,18446744073709551616\n", ""),
        (b"\xff1,a,PAID,1\n1,b,PAID,2\n", "b: 2\n"),
    ];
    for (input, want) in cases {
        let shown = String::from_utf8_lossy(input);
        assert_eq!(yours(input), *want, "report: {shown:?}");
        assert_eq!(reference(input), *want, "solution: {shown:?}");
    }
}

/// Compares both versions on many strange inputs. The generator is simple and
/// always starts the same way, so a failure can be repeated.
#[test]
fn agrees_with_the_reference_on_generated_input() {
    const PIECES: &[&[u8]] = &[
        b"2026-12-30",
        b"1",
        b"-",
        b",",
        b",",
        b",",
        b"PAID",
        b"PAID",
        b"paid",
        b"PENDING",
        b"a",
        b"shop-1",
        b"Z",
        b"7",
        b"0009",
        b"+",
        b" ",
        b"\t",
        b"\r",
        b"\x0c",
        b"\x0b",
        b"\n",
        b"\xff",
        "\u{a0}".as_bytes(),
        b"1,a,PAID,",
        b"2,b,PAID,30\n",
        b"18446744073709551615",
        b"1,c,PAID,4\n",
    ];
    let mut x = 42u64;
    let mut next = |n: usize| {
        x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (x >> 33) as usize % n
    };
    let mut not_empty = 0;
    for _ in 0..1000 {
        let input: Vec<u8> = (0..next(25)).flat_map(|_| PIECES[next(PIECES.len())]).copied().collect();
        let got = yours(&input);
        assert_eq!(got, reference(&input), "{:?}", String::from_utf8_lossy(&input));
        not_empty += usize::from(!got.is_empty());
    }
    assert!(not_empty > 100, "the generator should produce valid lines too");
}

#[test]
fn reference_memory_does_not_grow_with_input() {
    let (small, large) = (sample(1_000), sample(50_000));
    let (_, a) = measure(|| reference(small.as_bytes()));
    let (_, b) = measure(|| reference(large.as_bytes()));
    println!("{a:?}\n{b:?}");
    assert_eq!(a.count, b.count);
}
