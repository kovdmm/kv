#!/usr/bin/env bash
# usage: kv-random.sh [name] [count] [port]   (count 0 = run until Ctrl+C)

name=${1:-c$$}
count=${2:-0}
port=${3:-3000}

exec 3<>"/dev/tcp/127.0.0.1/$port" || exit 1

keys=(a b c)
i=0
while ((count == 0 || i < count)); do
    ((i++))
    key=${keys[RANDOM % 3]}
    case $((RANDOM % 3)) in
        0) cmd="set $key $name-$i" ;;
        1) cmd="get $key" ;;
        2) cmd="del $key" ;;
    esac

    printf '%s\n' "$cmd" >&3
    if ! IFS= read -r reply <&3; then
        echo "server closed the connection"
        break
    fi

    printf '[%s] %-18s -> %s\n' "$name" "$cmd" "$reply"
    sleep "0.$((RANDOM % 6 + 2))"
done

exec 3>&-
