Example commands for compiler use:

```bash
    # 1. compile: writes emulated_setup/pagerank.c and pagerank.out
    cargo run -- workloads/pagerank.pim
    
    # 2. run (run.sh looks for the program in the current folder)
    cd emulated_setup
    bash run.sh pagerank.out < ../workloads/email-Eu-core.csr
```