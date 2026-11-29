pub struct RollbackUF{
    par: Vec<usize>,
    hist: Vec<(usize,usize)>,
}

impl RollbackUF{
    const INF = usize::MAX/2;
    pub fn new(N:usize) -> usize{

    }

    pub fn merge(x:usize, y:usize){

    }
    
    pub fn root(x:usize) -> usize{
        if self.par[x] >= INF{x} else {root(par[x])}
    }

    pub fn same(x:usize, y:usize) -> bool{
        root(x) == root(y)
    }

    pub fn snapshot(){
        self.hist = vec![];
    }

    pub fn rollback(){
        while hist.len() > 0{undo();}
    }
    
}
