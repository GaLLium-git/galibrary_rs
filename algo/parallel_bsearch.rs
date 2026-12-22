    let mut left = vec![0usize;Q];
    let mut right = vec![len;Q];
    for _ in 0..30{
        let mut check = vec![vec![];len];
        for i in 0..Q{
            if left[i] < right[i]{check[(left[i]+right[i])/2].push(i);}
        }
        
        let mut uf = Dsu::new(W*H+7);
        for k in 0..len{
            uf.merge(edge[k].1,edge[k].2);
            for &i in check[k].iter(){
                if uf.same(query[i].0,query[i].1){right[i] = k;}
                else{left[i] = k+1};
            } 
        }
    }
    
    
    
