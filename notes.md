## Main issues with current code architecture:

- No way to bind transforms to a drawable to update shader *world uniform matrix*
- A single drawable could in theory be bound to multiple "game objects" and therefore render in multiple places with multiple transforms, and perhaps different shaders
- All programs need the uniform view and projection matrix parameters as the renderer calls "update_matrix_whatever" on each drawable
- Some shaders are incompatible with some type of drawables, but there is no safe guarantee for anything about this


## Prospects

- Needs to be able to control properly the rendering sequence of a drawable i.e. some signature `render(&self, &transform, &material)`
- Material could be a combination of **shader program, (optional) texture, (optional) attribute/parameters**

