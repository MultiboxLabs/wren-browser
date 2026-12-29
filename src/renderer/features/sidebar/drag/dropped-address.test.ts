import { describe, expect, test } from "bun:test";
import { addressesOf, fileAddress } from "./dropped-address";

describe("fileAddress", () => {
  test("encodes POSIX absolute paths", () => {
    expect(fileAddress("/Users/alice/My File #1.html")).toBe("file:///Users/alice/My%20File%20%231.html");
  });

  test("encodes Windows drive paths", () => {
    expect(fileAddress("C:\\Users\\Alice Smith\\Doc #1 100%.pdf")).toBe(
      "file:///C:/Users/Alice%20Smith/Doc%20%231%20100%25.pdf"
    );
    expect(fileAddress("d:/Work/index.html")).toBe("file:///d:/Work/index.html");
    expect(fileAddress("C:\\")).toBe("file:///C:/");
  });

  test("encodes Windows UNC paths", () => {
    expect(fileAddress("\\\\server\\my share\\dir\\page #1.html")).toBe(
      "file://server/my%20share/dir/page%20%231.html"
    );
  });

  test("strips Windows extended-length prefixes", () => {
    expect(fileAddress("\\\\?\\C:\\Users\\Alice\\file.txt")).toBe("file:///C:/Users/Alice/file.txt");
    expect(fileAddress("\\\\?\\UNC\\server\\share\\file name.txt")).toBe("file://server/share/file%20name.txt");
  });
});

describe("addressesOf", () => {
  const link = (list: string) => ({ files: [], getData: () => list }) as unknown as DataTransfer;

  test("takes the first link, past any comment", () => {
    expect(addressesOf(link("# A page\r\nhttps://a.example/\r\nhttps://b.example/"))).toEqual(["https://a.example/"]);
  });

  test("takes only web and file addresses", () => {
    expect(addressesOf(link("file:///Users/alice/a.html"))).toEqual(["file:///Users/alice/a.html"]);
    expect(addressesOf(link("javascript:alert(1)"))).toEqual([]);
    expect(addressesOf(link("data:text/html,a"))).toEqual([]);
    expect(addressesOf(link(""))).toEqual([]);
  });
});
