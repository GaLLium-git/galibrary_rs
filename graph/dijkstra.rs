pub fn dijkstra(graph:&Vec<Vec<(usize,usize)>>, root:usize) -> Vec<u128>{
    const INF:u128 = u128::MAX/2;
    let N = graph.len();
    
    let mut check = vec![false;N+1];
    let mut cur = vec![INF;N+1];
    let mut pq = RadixHeap::new();
    cur[root] = 0;
    pq.push(cur[root]*N+root as u128);
    
    while !(pq.is_empty()) {
        let pos = pq.pop().unwrap()%N;
        if check[pos]{continue;}
        check[pos] = true;
        for &(nex,cost) in graph[pos].iter(){
            if cur[nex] > cur[pos]+cost as u128{
                cur[nex] = cur[pos]+cost as u128;
                pq.push(cur[nex]*N+nex as u128);
            }            
        }
    }
    cur
}


type T = u128;
pub struct RadixHeap{
    v:Vec<Vec<T>>,
    last:T,
}

impl RadixHeap{
    pub fn new() -> Self{
        Self{
            v: vec![vec![];T::BITS+1],
            last: 0,
        }
    }

    pub fn push(&mut self, x:T){
        self.v[(self.last^x).checked_ilog2().unwrap_or(!0)+1].push(x);
    }
    
    pub fn pop(&mut self) -> T{
        
    }
}
