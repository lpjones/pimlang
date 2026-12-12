Example commands for compiler use. These should be run from the base directory of the project.


```bash
    # 1. compile: writes emulated_setup/pagerank.c and pagerank.out
    cargo run -- workloads/pagerank.pim
    
    # 2. run (run.sh looks for the program in the current folder)
    cd emulated_setup
    bash run.sh pagerank.out < ../workloads/email-Eu-core.csr
```

Running the compiler will most likely lead to the following errors if you are
not on a NUMA machine:

```text
gcc failed compiling emulated_setup/pagerank.c:
In file included from emulated_setup/pagerank.c:6:
emulated_setup/pim_ops.h:4:10: fatal error: 'numa.h' file not found
    4 | #include <numa.h>
      |          ^~~~~~~~
1 error generated.
In file included from emulated_setup/pim_ops.c:1:
emulated_setup/pim_ops.h:4:10: fatal error: 'numa.h' file not found
    4 | #include <numa.h>
      |          ^~~~~~~~
1 error generated.
```
