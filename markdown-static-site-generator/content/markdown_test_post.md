---
title: "Markdown Rendering Test"
date: "December 12, 2026"
author: "Google Gemini, Faheem Khan"
tags: [ai-generated,markdown,rust,example]
description: "A kitchen-sink sample document to verify headings, prose spacing, blockquotes, code blocks, tables, and inline formatting."
---

This is a sample paragraph written in Markdown to test how your static blog shell renders body copy. It includes **bold text**, *italic text*, ***bold and italic text***, ~~strikethrough~~, and an [inline link](https://example.com) to verify accent and hover colors.

## Typography & Headings

Using semantic headings establishes a clear visual hierarchy inside your `.prose` container.

### Lists & Task Items

Unordered list:
- Semantic HTML for accessibility and longevity
- CSS custom properties for effortless theming
- Zero client-side JavaScript required

Ordered list:
1. Write content in Markdown
2. Convert Markdown to HTML
3. Wrap the output in your static HTML shell

Task list:
- [x] Create base CSS layout
- [x] Add dark mode support
- [ ] Verify Markdown rendering

## Blockquotes & Inline Code

> "Good design is as little design as possible." — Dieter Rams

You can also highlight inline code snippets like `const theme = 'dark';` or reference CSS variables such as `--max-width`.

## Code Block

Here is a fenced code block to test syntax spacing, horizontal scrolling, and contrast in both light and dark modes:

```javascript
function formatPostDate(dateString) {
  const options = { year: 'numeric', month: 'long', day: 'numeric' };
  return new Date(dateString).toLocaleDateString('en-US', options);
}

console.log(formatPostDate('2026-12-24'));
```

## Table

| Element | CSS Selector | Status |
| :--- | :--- | :---: |
| Body copy | `.prose` | Ready |
| Inline code | `.prose code` | Ready |
| Preformatted block | `.prose pre` | Ready |
| Blockquote | `.prose blockquote` | Ready |

---

### Image
#### Inserted at compile time
![Other worlds](./assets/damir-omerovic-UMaGtammiSI-unsplash.jpg)

*Other worlds by [Damir Omerović](https://unsplash.com/@odamire)*

#### Externally Loaded
![A starry night sky with meteor streaks above dark mountains and a reflective lake.](https://images.unsplash.com/photo-1787894565548-0df8b29874bb)

*A starry night sky with meteor streaks above dark mountains and a reflective lake. (Glacier National Park, Montana, USA) by [Ryan Kim](https://unsplash.com/@ryankim246)*