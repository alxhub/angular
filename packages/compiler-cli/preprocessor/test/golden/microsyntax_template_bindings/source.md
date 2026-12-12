# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["microsyntax.component.ts"]
}
```

# /microsyntax.component.ts
```ts
import { Component } from '@angular/core';
import { AsyncPipe, NgFor, NgIf } from '@angular/common';
import { Observable, of } from 'rxjs';

@Component({
  selector: 'app-microsyntax',
  template: `
    <ng-template #elseBlock>no</ng-template>
    <ng-template #thenBlock>then</ng-template>
    <ng-template #tpl let-v>{{ v }}</ng-template>
    <ul *ngFor="let i of items$ | async as list; index as idx; trackBy: track">{{ i }} {{ idx }} {{ list.length }}</ul>
    <div *ngIf="cond else elseBlock">yes</div>
    <div *ngIf="cond; then thenBlock; else elseBlock"></div>
    <div *ngIf="user | async as u">{{ u }}</div>
    <p *ngFor="let item of items; let i = index, let last = last">{{ item }} {{ i }} {{ last }}</p>
    <p *ngFor="let item of [1, 2, 3]; trackBy: track">{{ item }}</p>
    <p *ngIf="a ? 'x;y' : 'z'">semicolon in a string</p>
    <span *ngTemplateOutlet="tpl; context: {$implicit: 1}"></span>
  `,
  standalone: true,
  imports: [AsyncPipe, NgFor, NgIf],
})
export class MicrosyntaxComponent {
  items$: Observable<number[]> = of([1, 2]);
  items = [1, 2];
  user: Observable<string> = of('u');
  cond = true;
  a = true;
  track(index: number) {
    return index;
  }
}
```
