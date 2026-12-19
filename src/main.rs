mod functions;
mod loops;

fn main () {
    let l = loops::looper();
    let f = functions::interproduct(10,20,30);
    print!("{f}");
    print!("{:?}", l);
}