pub struct RollbackUF{
    par: Vec<usize>,
    hist: Vec<(usize,usize)>,
}

impl RollbackUF{
    const INF = usize::MAX/2;
    pub fn new(N:usize) -> Self{
        Self{
            par: vec![INF+1;N],
            hist: vec![],
        }
    }

    pub fn merge(x:usize, y:usize){

    }
    
    pub fn root(x:usize) -> usize{
        if self.par[x] >= INF{x} else {root(par[x])}
    }
    pub fn size(x:usize) -> usize{
        self.par[self.root[x]]-INF
    }
    pub fn same(x:usize, y:usize) -> bool{
        self.root(x) == self.root(y)
    }

    pub fn undo(){
        
    }
    pub fn snapshot(){
        self.hist = vec![];
    }
    pub fn rollback(){
        while hist.len() > 0{undo();}
    }
}
