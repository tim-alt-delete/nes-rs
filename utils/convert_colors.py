#!/usr/bin/env python3
'''
This script just formats the colors.csv so it can be copied 
directly to colors.rs.
'''
n = 1

with open('colors.csv', 'r') as f:
    for line in f.readlines():
        line.strip()
        r, g, b = line.split()
        print("({}, {}, {}),".format(hex(int(r)), hex(int(g)), hex(int(b))), end="")
        if n % 3 == 0:
            # 3 per line
            print()
        n += 1
