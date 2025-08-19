This project exists to demonstrate an issue found with Leptos Router, where it seems that percent
encoded newline (`%0A`) is stripped from the updated browser location, after clicking an anchor link
where the encoding was used in the `href`.

To demonstrate the issue, run `trunk serve --open` and then click the `Click me!` link. The browser
location should show the URL now as `http://localhost.:3000?test=helloworld` but it should show
`http://localhost.:3000?test=hello%0Aworld`.

There is also a simple HTML file [validate-raw-html-works.html](./validate-raw-html-works.html) that
demonstrates that this doesn't seem to happen with the browser when not using Leptos Router.

I've reproduced this on Safari and Chrome.
