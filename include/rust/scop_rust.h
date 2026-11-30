#ifndef RUST_SCOP_H
# define RUST_SCOP_H

# include <stddef.h>
# include <stdint.h>

void	get_vec(size_t* len, size_t* capacity, uint8_t** array);
void	destroy_vec(size_t len, size_t capacity, uint8_t* array);

void	parse_obj(char* file_name);

#endif