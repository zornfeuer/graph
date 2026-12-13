//! Small independent oracles. None of these use the production graph iterators.
use graph::{Csr, Embedded, Grow, Separate, VertexId, algorithms::*, schedule::*};
use proptest::prelude::*;

fn visit(rows: &[Vec<usize>], u: usize, order: &mut Vec<usize>) {
    if order.contains(&u) {
        return;
    }
    order.push(u);
    for &v in &rows[u] {
        visit(rows, v, order)
    }
}

proptest! {
    #[test]
    fn walks_and_cycles(n in 1usize..11, raw in prop::collection::vec((0usize..50,0usize..50),0..32)){
        let mut g=Embedded::default();
        let ids:Vec<_>=(0..n).map(|_|g.add_vertex(())).collect();
        let mut rows=vec![vec![];n];
        // No zero-length diagonal. A finite diagonal witnesses a nonempty cycle.
        let inf=n+1;
        let mut distance=vec![vec![inf;n];n];
        for (a,b) in raw{
            let (u,v)=(a%n,b%n);
            rows[u].push(v);
            distance[u][v]=1;
            g.add_edge(ids[u],ids[v],()).unwrap();
        }
        for k in 0..n{
            for i in 0..n{
                for j in 0..n{
                    distance[i][j]=distance[i][j].min(distance[i][k]+distance[k][j]);
                }
            }
        }
        let cyclic=(0..n).any(|i|distance[i][i]!=inf);
        prop_assert_eq!(has_cycle(&g),cyclic);
        for (start,dist) in distance.iter_mut().enumerate(){
            dist[start]=0;
            let mut preorder=vec![];
            visit(&rows,start,&mut preorder);
            let actual=dfs(&g,ids[start]).unwrap();
            prop_assert!(actual.iter().map(|v|v.index()).eq(preorder));
            let breadth=bfs(&g,ids[start]).unwrap();
            prop_assert!(breadth.iter().map(|v|dist[v.index()]).is_sorted());
            let mut indices:Vec<_>=breadth.into_iter().map(VertexId::index).collect();
            indices.sort_unstable();
            prop_assert!(indices.into_iter().eq((0..n).filter(|&i|dist[i]!=inf)));
        }
    }

    #[test]
    fn plans_respect_precedence_and_capacity(
        durations in prop::collection::vec(0u64..20,1..11),
        raw in prop::collection::vec((0usize..40,0usize..40),0..36),
        workers in 1usize..12,
    ){
        let n=durations.len();
        let mut graph=Separate::default();
        let ids:Vec<_>=durations.iter().map(|&duration|graph.add_vertex(Task{name:String::new(),duration})).collect();
        let mut edges=vec![];
        for (a,b) in raw{
            let (u,v)=(a%n,b%n);
            if u<=v{continue}
            edges.push((u,v));
            graph.add_edge(ids[u],ids[v],()).unwrap();
        }
        let scheduler=Scheduler::from_graph(Csr::from(graph));
        let plan=scheduler.plan().unwrap();
        // Repeated relaxation in input order, independent of Kahn's algorithm.
        let mut starts=vec![0;n];
        for _ in 0..n{
            for &(u,v) in &edges{starts[v]=starts[v].max(starts[u]+durations[u]);}
        }
        for (i,time) in plan.times.iter().enumerate(){
            prop_assert_eq!(time.start,starts[i]);
            prop_assert_eq!(time.finish,starts[i]+durations[i]);
        }
        prop_assert_eq!(plan.makespan,(0..n).map(|i|starts[i]+durations[i]).max().unwrap());
        prop_assert!(!plan.critical.is_empty());
        prop_assert!(plan.critical.windows(2).all(|pair|edges.contains(&(pair[0].index(),pair[1].index()))));
        prop_assert_eq!(plan.critical.iter().map(|v|durations[v.index()]).sum::<u64>(),plan.makespan);
        let mut free=vec![0;workers];
        let mut times=vec![None;n];
        let jobs=scheduler.limited(workers).unwrap();
        prop_assert_eq!(jobs.len(),n);
        for job in jobs{
            let i=job.task.index();
            prop_assert!(times[i].replace(job.time).is_none());
            prop_assert!(job.worker<workers);
            prop_assert!(free[job.worker]<=job.time.start);
            prop_assert_eq!(job.time.finish,job.time.start+durations[i]);
            free[job.worker]=job.time.finish;
        }
        for (u,v) in edges{
            prop_assert!(times[u].unwrap().finish<=times[v].unwrap().start);
        }
        let total=free.into_iter().max().unwrap();
        prop_assert!(total>=plan.makespan);
        if workers>=n{prop_assert_eq!(total,plan.makespan);}
    }
}
