//! A* with reopening. Positive weights and small finite graphs in this lab.
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const INF: u32 = 1_000_000;
type Graph = [Vec<(usize, u32)>; 4];

fn astar(graph: &Graph, start: usize, goal: usize, h: &[u32;4]) -> (Option<u32>,Vec<usize>) {
    let mut best=[INF;4]; best[start]=0;
    let mut queue=BinaryHeap::from([Reverse((h[start],0,start))]);
    let mut expanded=Vec::new();
    while let Some(Reverse((_,cost,node)))=queue.pop() {
        if cost!=best[node] {continue;}
        if node==goal {return (Some(cost),expanded);}
        expanded.push(node);
        for &(dest,weight) in &graph[node] {
            let alt=cost+weight;
            if alt<best[dest] {
                best[dest]=alt;
                queue.push(Reverse((alt+h[dest],alt,dest)));
            }
        }
    }
    (None,expanded)
}

fn check() -> usize {
    let edges:Vec<_>=(0..4).flat_map(|u|(0..4).filter(move |&v|u!=v).map(move |v|(u,v))).collect();
    let mut count=0;
    for mask in 0..1<<edges.len() {
        let mut g:Graph=std::array::from_fn(|_| Vec::new());
        let mut d=[[INF;4];4];
        for (u,row) in d.iter_mut().enumerate() {row[u]=0;}
        for (i,&(u,v)) in edges.iter().enumerate() {
            if mask>>i&1!=0 {
                let w=1+(i%5) as u32;
                g[u].push((v,w));d[u][v]=w;
            }
        }
        for k in 0..4 {for u in 0..4 {for v in 0..4 {
            d[u][v]=d[u][v].min(d[u][k]+d[k][v]);
        }}}
        for goal in 0..4 {
            let h=std::array::from_fn(|u| if u%2==1 && d[u][goal]<INF {d[u][goal]/2} else {0});
            for (start,row) in d.iter().enumerate() {
                let target=row[goal];
                assert_eq!(astar(&g,start,goal,&h).0,(target<INF).then_some(target));
                count+=1;
            }
        }
    }
    count
}

fn demo() -> (u32,Vec<usize>) {
    let g=[vec![(1,4),(2,2)],vec![(3,4)],vec![(1,1),(3,12)],vec![]];
    let (cost,expanded)=astar(&g,0,3,&[0,0,5,0]);
    assert_eq!(cost,Some(7)); assert_eq!(expanded,[0,1,2,1]);
    (cost.unwrap(),expanded)
}

fn main() {
    println!("checked {} start/goal fixtures",check());
    let (cost,expanded)=demo();
    println!("cost {cost}; expanded {expanded:?}");
}

#[test]
fn matches_oracle() { assert_eq!(check(),65536); demo(); }
