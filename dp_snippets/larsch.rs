//N頂点のDAG, l-rのコストf(l,r)
type T = i64;
fn Larsch(N:usize, mut f:impl FnMut(usize,usize)->T) -> Vec<T>{
    let mut min = vec![T::MAX;N]; min[0] = 0; min[N-1] = f(0,N-1);
    let mut arg = vec![0usize;N];

    fn solve(l:usize, r:usize, min:&mut Vec<T>, arg:&mut Vec<usize>, f:&mut impl FnMut(usize,usize)->T){
        if r == l+1 {return;}
        let m = (l+r)/2;
        for k in arg[l]..=arg[r]{
            (min[m],arg[m]) = (min[m],arg[m]).min((min[k]+f(k,m),k));
        }
        solve(l,m,min,arg,f);
        for k in l+1..=m{(min[r],arg[r]) = (min[r],arg[r]).min((min[k]+f(k,r),k));}
        solve(m,r,min,arg,f);
    }
    
    solve(0,N-1,&mut min,&mut arg,&mut f);
    min
}


/* スライドアクセス
    let mut sum = 0i64;
    let mut pss = vec![PrioritySum::new(),PrioritySum::new()];
    pss[0].set_k(M); pss[1].set_k(M);
    pss[0].push(V[0]); pss[1].push(V[0]);
    let mut cursor = vec![(0usize,0),(0,0)];
    let mut f = |t:usize,l:usize,r:usize| -> T{
        while cursor[t].0 > l{cursor[t].0 -= 1; pss[t].push(V[cursor[t].0]);}
        while cursor[t].1 < r{cursor[t].1 += 1; pss[t].push(V[cursor[t].1]);}
        while cursor[t].0 < l{pss[t].pop(V[cursor[t].0]); cursor[t].0 += 1;}
        while cursor[t].1 > r{pss[t].pop(V[cursor[t].1]); cursor[t].1 -= 1;}
        
        return if r-l+1 < M {i64::MAX} else{-pss[t].sum()+2*(C[r]-C[l])};
    };
    /*
    for i in 0..N{
        for j in i..N{
            eprintln!("{} {} {}",i,j,-f(0,i,j));
        }
    }
    */
    type T = i64;
    
    let mut min = vec![T::MAX;N]; min[0] = f(0,0,0); min[N-1] = f(0,0,N-1);
    let mut arg = vec![0usize;N];
    fn solve(l:usize, r:usize, min:&mut Vec<T>, arg:&mut Vec<usize>, f:&mut impl FnMut(usize,usize,usize)->T){
        if r == l+1 {return;}
        let m = (l+r)/2;
        for k in arg[l]..=arg[r]{
            (min[m],arg[m]) = (min[m],arg[m]).min((f(0,k,m),k));
        }
        solve(l,m,min,arg,f);
        for k in l+1..=m{(min[r],arg[r]) = (min[r],arg[r]).min((f(1,k,r),k));}
        solve(m,r,min,arg,f);
    }
    
    solve(0,N-1,&mut min,&mut arg,&mut f);
*/
