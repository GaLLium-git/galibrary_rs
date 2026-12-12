pub fn dijkstra(graph:&Vec<Vec<(usize,usize)>>, root:usize) -> Vec<usize>{
    use std::cmp::Reverse;
    const INF:usize = usize::MAX/2;
    let N = graph.len();
    
    let mut check = vec![false;N+1];
    let mut cur = vec![INF;N+1];
    let mut pq = BinaryHeap::new();
    cur[root] = 0;
    pq.push((INF-cur[root],root));
    
    while !(pq.is_empty()) {
        let (_,pos) = pq.pop().unwrap();
        if check[pos]{continue;}
        check[pos] = true;
        for &(nex,cost) in graph[pos].iter(){
            if cur[nex] > cur[pos]+cost{
                cur[nex] = cur[pos]+cost;
                pq.push((INF-cur[nex],nex)));
            }            
        }
    }
    cur
}

