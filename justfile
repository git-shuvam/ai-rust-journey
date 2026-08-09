set quiet
set ignore-comments
# set working-directory := invocation_dir()

_root:
    just -u -l

[working-directory(invocation_dir())]
run:
    -clear
    -cargo run -q


[working-directory(invocation_dir())]
bin opt:
    -clear
    -cargo run -q --bin={{opt}}

new opt:
    -clear;cargo new -q {{opt}}

commit:
    git add .
    git commit -m "$(date)"
    git push
