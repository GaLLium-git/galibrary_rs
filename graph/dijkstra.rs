pub fn dijkstra(graph:&Vec<Vec<(usize,usize)>>, root:usize) -> Vec<usize>{
    const INF:usize = usize::MAX/2;
    let N = graph.len();
    
    let mut check = vec![false;N+1];
    let mut cur = vec![INF;N+1];
    let mut pq = RadixHeap::new();
    cur[root] = 0;
    pq.push(cur[root]*N+root);
    
    while !(pq.is_empty()) {
        let pos = pq.pop().unwrap()%N;
        if check[pos]{continue;}
        check[pos] = true;
        for &(nex,cost) in graph[pos].iter(){
            if cur[nex] > cur[pos]+cost{
                cur[nex] = cur[pos]+cost;
                pq.push(cur[nex]*N+nex);
            }            
        }
    }
    cur
}

pub struct RadixHeap{
    
}

impl RadixHeap{

}
