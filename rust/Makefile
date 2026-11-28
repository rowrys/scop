CARGO		:= cargo
NAME		:= libscop_rust.a

BUILD_DIR		:= ./target
CARGOFLAGS		:= --target-dir $(BUILD_DIR)
CARGO_OUT		:= $(BUILD_DIR)/armv6k-nintendo-3ds/debug/$(NAME)
LIB_DIR			:= ../scop_rust/lib
LIB_OUT			:= $(LIB_DIR)/$(NAME)

all: $(LIB_OUT)

cargo_build:
	$(CARGO) 3ds build $(CARGOFLAGS)

$(LIB_OUT): cargo_build
	@mkdir -p $(LIB_DIR)
	@cp -u $(CARGO_OUT) $(LIB_OUT)

clean:
	rm -f $(LIB_OUT)

fclean: clean
	rm -rf $(BUILD_DIR)

re: fclean all

.PHONY: all clean fclean re cargo_build