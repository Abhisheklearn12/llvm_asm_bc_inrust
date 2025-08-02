### I Leanrnt to use "+nightly", asm (assembly), llvm-ir (llvm intermediate representation), llvm-bc (llvm bytecode).

#### 1. If you really want no warning, emit each format separately:
```
1. rustc +nightly -C opt-level=3 -C target-cpu=native --emit=llvm-ir -o target/main.ll src/main.rs
2. rustc +nightly -C opt-level=3 -C target-cpu=native --emit=asm -o target/main.s src/main.rs
3. rustc +nightly -C opt-level=3 -C target-cpu=native --emit=llvm-bc -o target/main.bc src/main.rs
```
#### 2. 
```
rustc +nightly -C opt-level=3 -C target-cpu=native --emit=llvm-ir,asm,llvm-bc -o target/main src/main.rs

(Note: I would give some warning, ignore this, it's just for files and nothing to worry)
```
