use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};
use thaw::ssr::SSRMountStyleProvider;
use thaw::*;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <SSRMountStyleProvider>
            <!DOCTYPE html>
            <html lang="en">
                <head>
                    <meta charset="utf-8"/>
                    <meta name="viewport" content="width=device-width, initial-scale=1"/>
                    <AutoReload options=options.clone() />
                    <HydrationScripts options/>
                    <MetaTags/>
                </head>
                <body>
                    <App/>
                </body>
            </html>
        </SSRMountStyleProvider>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/thaw-test.css"/>

        // sets the document title
        <Title text="Welcome to Leptos"/>

        // content for this welcome page
        <ConfigProvider>
            <Router>
                <main>
                    <Routes fallback=|| "Page not found.".into_view()>
                        <Route path=StaticSegment("") view=HomePage/>
                    </Routes>
                </main>
            </Router>
        </ConfigProvider>
    }
}

/// Renders the home page of your application.
#[component]
fn HomePage() -> impl IntoView {
    view! {
        <Layout has_sider=false>
        <Layout class="bg-white w-screen min-h-screen">
            <LayoutHeader attr:class="flex flex-row justify-between items-center w-full h-full bg-[#888888] p-4">
               <h1 class="font-bold text-white text-2xl"> "ToDo.ly"</h1>
               <Icon class="text-white" width="2rem" height="2rem" icon=icondata::ChMenuHamburger />
            </LayoutHeader>
            <Layout attr:class="flex flex-col h-full w-full bg-[#ffffff]">
            <Accordion class="mx-0" multiple=true>
            <AccordionItem class="sticky" value="shopping">
            <AccordionHeader slot>
                <p class="font-bold">"Shopping"</p>
            </AccordionHeader>
            <Flex class="">
            <Table>
            <TableHeader>
            <TableRow>
            <TableHeaderCell class="font-bold">"Item"</TableHeaderCell>
            <TableHeaderCell class="font-bold">"Qty"</TableHeaderCell>
            <TableHeaderCell class="font-bold">
            <TableCellLayout class="justify-end">
            <Icon class="font-bold" icon=icondata::VsAdd/>
            </TableCellLayout>
            </TableHeaderCell>
            </TableRow>
            </TableHeader>
            <TableBody>
            <TableRow>
            <TableCell>
            <TableCellLayout>
            "Bread"
            </TableCellLayout>
            </TableCell>
            <TableCell>
            <TableCellLayout>
            ""
            </TableCellLayout>
            </TableCell>
            <TableCell class="pr-0">
            <TableCellLayout class="justify-end">
            <Checkbox />
            </TableCellLayout>
            </TableCell>
            </TableRow>
            </TableBody>
            </Table>
            </Flex>
        </AccordionItem>
        <AccordionItem  value="payments">
            <AccordionHeader slot>
                <h2 class="font-bold">"Payments"</h2>
            </AccordionHeader>
            <Flex class="mx-0 my-2">
            <Table>
            <TableHeader>
            <TableRow class="gap-x-4">
            <TableHeaderCell class="font-bold">"Desc."</TableHeaderCell>
            <TableHeaderCell class="font-bold">"Amt"</TableHeaderCell>
            <TableHeaderCell class="font-bold">"Due"</TableHeaderCell>
            </TableRow>
            </TableHeader>
            <TableBody>
            <TableRow class="gap-x-4">
            <TableCell>
            <TableCellLayout>
            "Body Corporate Fees"
            </TableCellLayout>
            </TableCell>
            <TableCell>
            <TableCellLayout class="w-[3rem]">
            "$449.85"
            </TableCellLayout>
            </TableCell>
            <TableCell>
            // <TableCellLayout>
            <DatePicker attr:class={move || "[&_span]:w-[8rem] [&_.thaw-date-picker-date-panel]:!w-[7rem]".to_string()} size=DatePickerSize::Small/>
            // </TableCellLayout>
            </TableCell>
            <TableCell>
            <TableCellLayout class="justify-end">
            <Checkbox />
            </TableCellLayout>
            </TableCell>
            </TableRow>
            </TableBody>
            </Table>
            </Flex>
        </AccordionItem>
    </Accordion>
            </Layout>
        </Layout>
    </Layout>
    }
}
