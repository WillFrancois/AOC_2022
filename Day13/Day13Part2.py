file_input = open("input.txt")
file_input = file_input.readlines()

file_input = list(map(lambda x: x.strip(), file_input))
cur_index = 1

def createStacks():
	for i in file_input:
		if i == "":
			file_input.remove(i)

def compareStacks(stack1, stack2):
	stack1_idx = 0
	stack2_idx = 0

	while True:

		if stack1_idx == len(stack1) and stack2_idx < len(stack2):
			return True
		elif stack1_idx < len(stack1) and stack2_idx == len(stack2):
			return False
		elif stack1_idx == len(stack1) or stack2_idx == len(stack2):
			return None

		#Both ints
		if type(stack1[stack1_idx]) == int and type(stack2[stack2_idx]) == int:
			if stack1[stack1_idx] < stack2[stack2_idx]:
				return True
			elif stack1[stack1_idx] > stack2[stack2_idx]:
				return False

		#Both lists
		if type(stack1[stack1_idx]) == list and type(stack2[stack2_idx]) == list:
			result = compareStacks(stack1[stack1_idx], stack2[stack2_idx])
			if result != None:
				return result

		#One or other
		if type(stack1[stack1_idx]) == list and type(stack2[stack2_idx])  == int:
			result = compareStacks(stack1[stack1_idx], [stack2[stack2_idx]])
			if result != None:
				return result

		elif type(stack2[stack2_idx]) == list and type(stack1[stack1_idx])  == int:
			result = compareStacks([stack1[stack1_idx]], stack2[stack2_idx])
			if result != None:
				return result

		stack1_idx += 1
		stack2_idx += 1

createStacks()
file_input.append("[[2]]")
file_input.append("[[6]]")

while cur_index < len(file_input):
	if cur_index < 1:
		cur_index = 1
	if compareStacks(eval(file_input[cur_index-1]), eval(file_input[cur_index])):
		cur_index += 1
	else:
		file_input[cur_index], file_input[cur_index-1] = file_input[cur_index-1], file_input[cur_index]
		cur_index -= 1

print((file_input.index("[[2]]")+1) * (file_input.index("[[6]]")+1))
