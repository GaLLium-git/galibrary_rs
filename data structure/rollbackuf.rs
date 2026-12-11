pub struct RollbackUF{
    par: Vec<usize>,
    hist: Vec<(usize,usize)>,
}

impl RollbackUF{
    const INF:usize = usize::MAX/2;
    pub fn new(N:usize) -> Self{
        Self{
            par: vec![Self::INF+1;N],
            hist: vec![],
        }
    }

    pub fn merge(&mut self, mut x:usize, mut y:usize){
        x = self.root(x);y=self.root(y);
        if x == y{return;}
        self.hist.push((x,self.par[x]));self.hist.push((y,self.par[y]));
        if self. par[x] < self.par[y]{(x,y) = (y,x);}
        self.par[x] += self.par[y]-Self::INF;
        self.par[y] = x;
    }
    
    pub fn root(&self, x:usize) -> usize{
        if self.par[x] >= Self::INF {x} else {self.root(self.par[x])}
    }
    pub fn size(&self, x:usize) -> usize{
        self.par[self.root(x)]-Self::INF
    }
    pub fn same(&self, x:usize, y:usize) -> bool{
        self.root(x) == self.root(y)
    }

    pub fn undo(&mut self){
        if self.hist.len() == 0{return;}
        let (y,py) = self.hist.pop().unwrap(); self.par[y] = py;
        let (x,px) = self.hist.pop().unwrap(); self.par[x] = px;
    }

    pub fn snapshot(&mut self){
        self.hist = vec![];
    }
    pub fn rollback(&mut self){
        while self.hist.len() > 0{self.undo();}
    }
}
