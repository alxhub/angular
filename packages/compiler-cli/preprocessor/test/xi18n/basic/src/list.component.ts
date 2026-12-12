import {Component} from '@angular/core';

@Component({
  selector: 'app-list',
  template: `<ul>
    <li i18n="list|item">   Item   with   spaces   </li>
    <li i18n>Same text</li>
    <li>{count, plural, one {one} other {many}}</li>
  </ul>`,
})
export class ListComponent {
  count = 1;
}
