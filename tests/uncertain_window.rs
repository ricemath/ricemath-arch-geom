//! Smoke and derivative checks for the window shading `_u` forms.
use ricemath_arch_geom::shade::*;
use ricemath_arch_geom::uncertain::Measured;
#[test]
fn smoke() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = finite_overhang_shade_u(m(1.0,0.01), m(0.1,0.01), m(0.2,0.01), m(0.2,0.01), m(1.0,0.01), m(1.0,0.01), m(0.8,0.01), m(0.3,0.01)).unwrap();
    println!("{:?}", r);
    let p = finite_overhang_shade_propagate([1.0,0.1,0.2,0.2,1.0,1.0,0.8,0.3],[0.01;8],None).unwrap();
    let f = |x:[f64;8]| finite_overhang_shade(&FiniteOverhang{projection:x[0],gap:x[1],left:x[2],right:x[3]},x[4],x[5],x[6],x[7]).unwrap();
    let base=[1.0,0.1,0.2,0.2,1.0,1.0,0.8,0.3];
    for i in 0..8 { let mut a=base; let mut b=base; a[i]+=1e-6; b[i]-=1e-6; let fd=(f(a)-f(b))/2e-6; println!("{i} {fd} {}", p.gradient[i]); assert!((fd-p.gradient[i]).abs()<1e-6);}
    assert_eq!(r.value.to_bits(), f(base).to_bits());
}
