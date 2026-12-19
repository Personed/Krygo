import sys


def main():
    sys.stdin.reconfigure(encoding="utf-8")
    count = int(sys.stdin.readline())
    total = 0
    for _ in range(count):
        track, time = sys.stdin.readline().split(",")
        ms = int(time)
        if track == "São Paulo" and ms < 90000:
            total += ms
    print(total)


main()
