python := "python3"
project := "main"

install:
    {{python}} -m pip install -e .

auth:
    {{python}} -m {{project}} auth

session:
    {{python}} -m {{project}} session

config:
    {{python}} -m {{project}} config

scrobble:
    {{python}} -m {{project}} scrobble {{@}}

run:
    {{python}} -m {{project}} {{@}}

sh:
    bash run.sh {{@}}
