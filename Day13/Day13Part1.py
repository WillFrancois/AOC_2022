file_input = open("input.txt")
file_input = file_input.readlines()

file_input = list(map(lambda x: x.strip(), file_input))
cur_index = 0
accum = 0
indices = 1

def createStacks(index):
	stack1 = eval(file_input[index])
	stack2 = eval(file_input[index + 1])

	return stack1, stack2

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

while cur_index < len(file_input):
	stack1, stack2 = createStacks(cur_index)
	if compareStacks(stack1, stack2):
		accum += indices
	else:
		pass
	cur_index += 3
	indices += 1

print(accum)