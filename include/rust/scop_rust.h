#ifndef RUST_SCOP_H
# define RUST_SCOP_H

# include <stddef.h>
# include <stdint.h>

uint8_t	hello_rust(void);
void	get_vec(size_t* len, size_t* capacity, uint8_t** array);
void	destroy_vec(size_t len, size_t capacity, uint8_t* array);

#endif