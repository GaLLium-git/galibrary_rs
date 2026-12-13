pub fn dijkstra(graph:&Vec<Vec<(usize,usize)>>, root:usize) -> Vec<usize>{
    const INF:usize = usize::MAX/2;
    let N = graph.len();
    
    let mut check = vec![false;N+1];
    let mut cur = vec![INF;N+1];
    let mut pq = RadixHeap::new();
    cur[root] = 0;
    pq.push(cur[root] as u128*N as u128+root as u128);
    
    while !(pq.is_empty()) {
        let pos = (pq.pop().unwrap()%N as u128) as usize;
        if check[pos]{continue;}
        check[pos] = true;
        for &(nex,cost) in graph[pos].iter(){
            if cur[nex] > cur[pos]+cost{
                cur[nex] = cur[pos]+cost;
                pq.push(cur[nex] as u128*N as u128+nex as u128);
            }            
        }
    }
    cur
}


type T = u128;
pub struct RadixHeap{
    v:Vec<Vec<T>>,
    min:T,
    sz:usize,
}

impl RadixHeap{
    pub fn new() -> Self{
        Self{
            v: vec![vec![];T::BITS as usize+1],
            min: 0,
            sz: 0,
        }
    }

    pub fn push(&mut self, x:T){
        self.sz += 1;
        self.v[((self.min^x).checked_ilog2().unwrap_or(!0)+1) as usize].push(x);
    }
    
    pub fn pop(&mut self) -> Option<T>{
        if self.sz == 0{return None;}
        
        let mut itr = 0usize;
        while self.v[itr].len() == 0{itr += 1;}
        if itr > 0{
            let old = std::mem::take(&mut self.v[itr]);
            let nin = *old.iter().min().unwrap();
            for &x in old.iter(){
                self.v[((nin^x).checked_ilog2().unwrap_or(!0)+1) as usize].push(x);
            }
            self.min = nin;
        }

        self.sz -= 1; self.v[0].pop();
        return Some(self.min); 
    }

    pub fn is_empty(&self) -> bool{
        self.sz == 0
    }
}
