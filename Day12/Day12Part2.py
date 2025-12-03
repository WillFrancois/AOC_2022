input = open("input.txt", "r")

node_map = []
queue = []
happened = []

start = (0, 0)
end = (0, 0)
first_traverser = {"position": (0, 0), "elevation": 0, "distance": 0}


def manhattan(pos1, pos2):
    return abs(pos1[0]-pos2[0]) + abs(pos1[1]-pos2[1])


def traverse_map(traverser):
    if traverser["position"] in happened:
        print(traverser)
        return
    else:
        happened.append(traverser["position"])
    print(traverser)
    # Up check
    if traverser["position"][0] > 0:
        if node_map[traverser["position"][0]-1][traverser["position"][1]] >= traverser["elevation"] - 1:
            queue.append({"position": (traverser["position"][0]-1, traverser["position"][1]), "elevation": node_map[traverser["position"][0]-1][traverser["position"][1]], "distance": traverser["distance"] + 1})
            # print("added node", queue[len(queue)-1])
    # Down check
    if traverser["position"][0] < len(node_map) - 1:
        if node_map[traverser["position"][0]+1][traverser["position"][1]] >= traverser["elevation"] - 1:
            queue.append({"position": (traverser["position"][0]+1, traverser["position"][1]), "elevation": node_map[traverser["position"][0]+1][traverser["position"][1]], "distance": traverser["distance"] + 1})
            # print("added node", queue[len(queue)-1])
    # Left check
    if traverser["position"][1] > 0:
        if node_map[traverser["position"][0]][traverser["position"][1]-1] >= traverser["elevation"] - 1:
            queue.append({"position": (traverser["position"][0], traverser["position"][1]-1), "elevation": node_map[traverser["position"][0]][traverser["position"][1]-1], "distance": traverser["distance"] + 1})
            # print("added node", queue[len(queue)-1])
    # Right check
    if traverser["position"][1] < len(node_map[traverser["position"][0]]) - 1:
        if node_map[traverser["position"][0]][traverser["position"][1]+1] >= traverser["elevation"] - 1:
            queue.append({"position": (traverser["position"][0], traverser["position"][1]+1), "elevation": node_map[traverser["position"][0]][traverser["position"][1]+1], "distance": traverser["distance"] + 1})
            # print("added node", queue[len(queue)-1])


for line in input.readlines():
    row = []
    revised_line = line.strip()
    for char in revised_line:
        if char == 'S':
            row.append(0)
            continue
        if char == 'E':
            row.append(27)
            continue
        row.append(ord(char)-96)
    node_map.append(row)

for y in range(0, len(node_map)):
    for x in range(0, len(node_map[y])):
        if node_map[y][x] == 0:
            start = (y, x)
        if node_map[y][x] == 27:
            end = (y, x)

first_traverser["position"] = end
first_traverser["elevation"] = 27
queue.append(first_traverser)

while True:
    if queue[0]["elevation"] == 1:
        print(queue[0])
        break
    traverse_map(queue[0])
    # queue.sort(key=lambda x: x["distance"])
    queue.pop(0)