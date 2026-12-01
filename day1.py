file = open("input.txt", "r")

content = file.read()
file.close()

part1 = True
part2 = False

if part1:
    splited = content.splitlines()

    ids = {}
    for split in splited:
        if not split in ids:
            ids[split] = 1
        else:
            ids[split] += 1
    
    sorted_ids = sorted(ids.values())
    
    for i in range(len(sorted_ids)):
        for ID in ids:
            if ids[ID] == sorted_ids[i]:
                sorted_ids[i] = (ID, sorted_ids[i])
    print(sorted_ids)

    print(int(sorted_ids[-1][0]) * int(sorted_ids[-2][0]) * int(sorted_ids[-3][0]))

if part2:
    sums = 0

    print(f"Part 2: {sums}")


    
