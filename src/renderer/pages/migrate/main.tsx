import { boot } from "@/boot";
import { strings } from "@/strings";
import "./migrate.css";
import { Migrate } from "./migrate";

// The tab's title, from the catalog, as index.html can't read it.
document.title = strings.import.page.tabTitle;
boot(Migrate);
