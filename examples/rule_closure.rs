//! Definite Horn closure over four Boolean facts.
fn close(mut known: u8, rules: &[(u8,u8)]) -> u8 {
    loop {
        let before=known;
        for &(need, adds) in rules {
            if known & need == need { known |= adds; }
        }
        if before == known { return known; }
    }
}
fn oracle(facts:u8, rules:&[(u8,u8)]) -> u8 {
    (0..16).filter(|&m| m & facts == facts && rules.iter().all(
        |&(need,adds)| m & need != need || m & adds == adds
    )).fold(15, |a,m| a & m)
}
fn check() -> usize {
    let pool: Vec<_>=(0..16).flat_map(|b| (0..4).map(move |i| (b, 1<<i))).collect();
    let mut count=0;
    for (i,&a) in pool.iter().enumerate() {
        for &b in &pool[i..] {
            let rules=[a,b];
            for facts in 0..16 {
                assert_eq!(close(facts,&rules),oracle(facts,&rules));
                count+=1;
            }
        }
    }
    count
}
#[test]
fn compare_every_fixture() { assert_eq!(check(), 33280); }
fn main() {
    println!("checked {} rule/fact fixtures",check());
    println!("garden closure mask: {}",close(3,&[(4,8),(3,4)]));
}
