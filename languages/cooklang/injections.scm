; Recovery can place earlier steps in an ERROR before a late frontmatter node.
((recipe . (frontmatter (frontmatter_content) @content))
 (#set! language "yaml"))
