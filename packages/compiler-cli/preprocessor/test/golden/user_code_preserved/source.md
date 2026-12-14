# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["app.ts"]
}
```

# /app.ts
```ts
import { Component } from '@angular/core';

// Code outside the compiled class is carried through unchanged: a declaration list whose first
// initializer is an arrow returning a binding named `string` keeps its comma, and a generic arrow
// function keeps its type parameter list as written.
const string = 'text';
export const label = () => string,
  other = 1;
export const identity = <T>(value: T) => value;

@Component({
  selector: 'app-root',
  template: '{{ greeting }}',
})
export class App {
  greeting = identity(label()) + other;
}
```
