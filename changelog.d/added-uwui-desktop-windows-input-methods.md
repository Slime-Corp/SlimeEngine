- uwui's desktop host lets a person write Chinese, Japanese, Korean or any other language through
  Windows' input methods, its emoji panel and its touch keyboard, tried on Windows Server 2025: the
  text composed shows in the field, the method's window beside it, and a secret takes the keys alone
  (ADR-0389). `uwui::host::Input::DeleteAround` becomes `EditAround`, which also deletes the
  selection and writes after the caret.
