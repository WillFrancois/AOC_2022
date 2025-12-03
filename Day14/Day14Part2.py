import re

input_file = open("input.txt", "r")

x_pattern = "\d{1,}(?=,)"
y_pattern = "(?<=,)\d{1,}"

x_matches = None
y_matches = None

lines = input_file.readlines()

grid = []
floor_level = 0

for i in range(0, 10000):
    grid_y = []
    for j in range(0, 10000):
        grid_y.append(".")
    grid.append(grid_y)

points = []

#Find X and Y pos and create grid
for i in lines:
    x_matches = re.findall(x_pattern, i)   
    x_matches = [int(x) for x in x_matches]

    y_matches = re.findall(y_pattern, i)
    y_matches = [int(y) for y in y_matches]

    for n in y_matches:
        if n > floor_level:
            floor_level = n + 2

    for i in range(0, len(x_matches)):
        points.append([x_matches[i], y_matches[i]])

    for i in range(1, len(points)):
        #If Xs are the same
        if points[i][0] == points[i-1][0]:
            for j in range(min(points[i][1], points[i-1][1]), max(points[i][1], points[i-1][1]) + 1):
                grid[points[i][0]][j] = "#"

        #If Ys are the same
        if points[i][1] == points[i-1][1]:
            for j in range(min(points[i][0], points[i-1][0]), max(points[i][0], points[i-1][0]) + 1):
                grid[j][points[i][1]] = "#"

    points.clear()

for i in range(0, 10000):
    grid[i][floor_level] = "#"

#Create sand and drop according to instructions
sand_grid_x = 500
sand_grid_y = 0
sand_count = 0

while True:
    match grid[sand_grid_x][sand_grid_y+1]:
        case ".":
            sand_grid_y += 1
            continue
        case _:
            if grid[sand_grid_x-1][sand_grid_y+1] == ".":
                sand_grid_x -= 1
                sand_grid_y += 1
            elif grid[sand_grid_x+1][sand_grid_y+1] == ".":
                sand_grid_x += 1
                sand_grid_y += 1
            else:
                grid[sand_grid_x][sand_grid_y] = "o"
                sand_count += 1
                if sand_grid_x == 500 and sand_grid_y == 0:
                    print(sand_count)
                    break
                sand_grid_x = 500
                sand_grid_y = 0
