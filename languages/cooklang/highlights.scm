["@" "#" "~"] @operator
(ingredient_name) @variable
(recipe_reference) @link_uri
(cookware_name) @type
(timer_name) @function

(quantity_value) @number
(percent_separator) @operator
(quantity_unit) @constant
(preparation_content) @string
["(" ")"] @punctuation.bracket

(section_name) @title
(recipe_note) @comment.doc
[(comment) (block_comment)] @comment
(metadata_key) @property
(metadata_value) @string
":" @punctuation.delimiter
"---" @punctuation.special
