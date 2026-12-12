Example commands for interpreter use:

```bash
    echo 1 | cargo run -p interpreter -- tests/helloworld.pim
    cargo run -p interpreter -- tests/malloc.pim
    cargo run --release -p interpreter -- workloads/linklist.pim < workloads/linked_list.lst
    cargo run --release -p interpreter -- workloads/pagerank.pim < workloads/email-Eu-core.csr
```
