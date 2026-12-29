- Two programs that cook the same new files at once, as an editor beside `slime-cook watch`, give them one ID
  each, that of the metadata file written first (`slime_files::write_new`), and a link in the place of a
  metadata file is refused rather than replaced.
- `slime-cook upgrade` leaves a scene file that another program saves meanwhile as that program saved it.
