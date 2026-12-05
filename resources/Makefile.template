CXX = g++
CXXFLAGS = -Wall -Wextra -std=c++17

TARGET = {{NAME}}
SOURCE = {{NAME}}.cpp

all: $(TARGET)

$(TARGET): $(SOURCE)
	$(CXX) $(CXXFLAGS) $(SOURCE) -o $(TARGET)

run: $(TARGET)
	./$(TARGET)

clean:
	rm -f $(TARGET)
