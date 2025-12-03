class Folder:
    def __init__(self, parent):
        self.folder_size = 0
        self.parent = parent
        self.files = []
        self.name = ""
        self.children = []


class File:
    def __init__(self, size, name):
        self.size = size
        self.name = name


working_directory = Folder(None)
file_size = 0
naming_file = False
naming_dir = False

with open("input.txt", "r") as input:
    for line in input:
        for word in line.split(' '):
            word = word.strip()
            if word == "..":
                working_directory.parent.folder_size += working_directory.folder_size
                working_directory = working_directory.parent
                naming_dir = False
                print("..")
            elif naming_dir and word != "..":
                new_dir = Folder(working_directory)
                working_directory.children.append(new_dir)
                working_directory = new_dir
                working_directory.name = word
                naming_dir = False
                print("naming dir...", word)
            elif naming_file:
                working_directory.files.append(File(file_size, word))
                naming_file = False
                print("naming file...")

            elif word == "cd":
                print("cd")
                naming_dir = True
            elif word.isnumeric():
                working_directory.folder_size += int(word)
                file_size += int(word)
                naming_file = True
                print("adjust filesize")

while working_directory.parent is not None:
    working_directory.parent.folder_size += working_directory.folder_size
    working_directory = working_directory.parent

working_directory = working_directory.children[0]

print(working_directory.folder_size)


def find_lower_folders(children_list):
    total_sum = 0
    for i in children_list:
        print(i.name, i.folder_size)
        if i.folder_size < 100000:
            total_sum += i.folder_size
        if len(i.children) > 0:
            find_lower_folders(i.children)
    return total_sum


print(find_lower_folders(working_directory.children))