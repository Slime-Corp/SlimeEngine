- A glTF file of a few kilobytes no longer makes the cooker, nor the editor that cooks as it starts, run
  out of memory by naming one thing many times: two buffers of the same bytes, embedded images that take
  more than the buffers hold, and scenes that pass `slime_cook::gltf_import::MAX_FILE_SCENES` are refused
  by name. A long name is cut in the labels of the meshes, and the import's time no longer grows with the
  square of the number of names.
