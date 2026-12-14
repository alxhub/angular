# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["test.component.ts"]
}
```

# /test.html
```html
<p>external</p>
```

# /test.component.ts
```ts
import { Component, ViewEncapsulation, contentChild, viewChild } from '@angular/core';

// Style text with line breaks, quotes and backslashes is printed as one string literal per
// style, both in the definition's `styles` and in the `ɵsetClassMetadata` decorator arguments.
@Component({
  selector: 'inline-styles',
  template: '<p>inline</p>',
  encapsulation: ViewEncapsulation.None,
  styles: [
    `
    .quote::before {
      content: "it's";
    }
    .slash::after { content: '\\2014'; }
    `,
    '.tab {\tcolor: red; }',
  ],
})
export class InlineStylesComponent {}

@Component({
  selector: 'external-template',
  templateUrl: './test.html',
  encapsulation: ViewEncapsulation.None,
  styles: `
    :host {
      font-family: 'Open Sans', "Helvetica";
    }
  `,
})
export class ExternalTemplateComponent {}

// A string locator is the query call's own argument, emitted as written.
@Component({
  selector: 'signal-queries',
  template: '<ng-content />',
})
export class SignalQueriesComponent {
  escaped = contentChild('it\'s');
  doubleQuoted = viewChild("say \"hi\"");
  noSubstitution = viewChild(`plain`);
}
```
