fn main() {
    
    let mut value=12345678;
    let ptr=&mut value as *mut i32 as *mut  u8;
    
    
 unsafe {
        println!("r1: {}", value);
        println!("r2: {:p}", ptr);
        *ptr.add(1)=100;
    }
print!("{}",value)
}

