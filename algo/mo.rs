fn mo(){
    let B = self.querys.len().isqrt();
    self.querys.sort_by_key(|&(l,r,_)| (l/B,r));
    let (mut nl, mut nr) = (0,0);
    //[l,r)
    for &(l,r,i) in querys.iter(){
        while nl > l{nl -= 1;add(nl);}
        while nr < r{add(nr);nr += 1;}
        while nl < l{del(nl);nl += 1;}
        while nr > r{nr -= 1;del(nr);}
        calc(i);
    }
}
