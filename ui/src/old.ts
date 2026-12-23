// What libraries use and WebView 80 to 91 does not have.
if (!Array.prototype.at) {
  Array.prototype.at = function (n: number) {
    return this[n < 0 ? this.length + n : n];
  };
}
if (!String.prototype.replaceAll) {
  String.prototype.replaceAll = function (from: string | RegExp, to: any) {
    return typeof from === 'string' ? this.split(from).join(typeof to === 'function' ? to(from) : to) : this.replace(from, to);
  };
}
