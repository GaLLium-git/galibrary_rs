//定数倍高速化を頑張ろう


/* avx512f
target_featureを付けるだけで通るように書こう(自分でも命令書けそうなループにするべき，ifとか変数間に依存があるのは良くない？)
storeu,add,sub,mask_add,maskz_add,mask_mov,maskz_mov,mask_blend,...
*/

use std::arch::x86_64::*;
fn main(){unsafe{solve();}}
#[target_feature(enable = "avx512f")]
unsafe fn solve(){
    for _ in 0..Q{
        let mut i = 0;
        while i+16 < N{
            let ss = _mm512_loadu_si512(S.as_ptr().add(i) as *const _);
            let xx = _mm512_set1_epi32(x);
            let sx = _mm512_cmpge_epi32_mask(ss,xx);
            let tt = _mm512_loadu_si512(T.as_ptr().add(i) as *const _);
            let yy = _mm512_set1_epi32(y);
            let ty = _mm512_cmpge_epi32_mask(tt,yy);
            let uu = _mm512_loadu_si512(U.as_ptr().add(i) as *const _);
            let zz = _mm512_set1_epi32(z);
            let uz = _mm512_cmpge_epi32_mask(uu,zz);
            ans += (sx&ty&uz).count_ones();
            i += 16;
        }
        for j in i..N{
            if S[j] >= x && T[j] >= y && U[j] >= z{ans += 1;}
        }
        println!("{}",ans);
    }
}
