using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Web.Script.Serialization;
using System.Windows.Forms;

internal static class PetCursorManager {
    const string Exe="PetCursor.exe", License="PetCursor-LICENSE.txt", Meta="manifest.json", Archive="PetCursor-win64.zip";
    static readonly string Root=AppDomain.CurrentDomain.BaseDirectory;
    static readonly string Backup=Path.Combine(Root,"PetCursor.previous.zip");
    static readonly JavaScriptSerializer Json=new JavaScriptSerializer{MaxJsonLength=65536};
    static string Temp(string dir) { return Path.Combine(dir,".pc-"+Guid.NewGuid().ToString("N")); }
    static string Hash(Stream s) {
        using(var sha=SHA256.Create()) return BitConverter.ToString(sha.ComputeHash(s)).Replace("-","");
    }
    static string Hash(string file) { using(var f=File.OpenRead(file))return Hash(f); }
    static void Require(bool ok,string error) { if(!ok)throw new InvalidDataException(error); }
    static string Value(Dictionary<string,object> m,string k) {
        object v;
        Require(m.TryGetValue(k,out v),"Missing field "+k);
        return Convert.ToString(v);
    }
    static string Protocol(Dictionary<string,object> info) {
        Require(Value(info,"protocol")=="1","Expected Smooth Bridge protocol 1.");
        string version=Value(info,"version");
        Require(Regex.IsMatch(version,@"\A[A-Za-z0-9.+-]{1,48}\z"),"Invalid version.");
        return version;
    }
    static string Probe(string exe) {
        // Only invoked for the developer's local build, never on imported files.
        var start=new ProcessStartInfo(exe,"--smooth-info"){
            UseShellExecute=false,CreateNoWindow=true,RedirectStandardOutput=true,StandardOutputEncoding=Encoding.UTF8};
        using(var p=Process.Start(start)) {
            var output=p.StandardOutput.ReadToEndAsync();
            if(!p.WaitForExit(5000)) {p.Kill();throw new Exception("Local build did not answer --smooth-info.");}
            Require(p.ExitCode==0,"Local build cannot report version.");
            return Protocol(Json.Deserialize<Dictionary<string,object>>(output.Result));
        }
    }
    static void Commit(string file,string dest,string old) {
        if(File.Exists(dest)) File.Replace(file,dest,old);
        else File.Move(file,dest);
    }
    static void Pack(string exe,string doc,string version,string dest) {
        Require(Path.GetExtension(dest).Equals(".zip",StringComparison.OrdinalIgnoreCase),"Output must be a ZIP.");
        string dir=Path.GetDirectoryName(dest);
        Directory.CreateDirectory(dir);
        string tmp=Temp(dir);
        try {
            using(var z=ZipFile.Open(tmp,ZipArchiveMode.Create)){
                z.CreateEntryFromFile(exe,Exe);
                z.CreateEntryFromFile(doc,License);
                using(var w=new StreamWriter(z.CreateEntry(Meta).Open(),new UTF8Encoding(false)))
                    w.Write(Json.Serialize(new {product="PetCursor",protocol=1,arch="x64",version=version,sha256=Hash(exe),licenseHash=Hash(doc)}));
            }
            Commit(tmp,dest,null);
        } finally {File.Delete(tmp);}
    }
    static ZipArchiveEntry Entry(ZipArchive z,string name,long max) {
        var e=z.GetEntry(name);
        Require(e!=null && e.Length>0 && e.Length<=max,"Invalid "+name);
        return e;
    }
    static void Extract(ZipArchiveEntry e,string path,string expected){
        using(var src=e.Open())
        using(var dst=new FileStream(path,FileMode.CreateNew,FileAccess.Write)){
            byte[] buf=new byte[65536];
            int read;
            while((read=src.Read(buf,0,buf.Length))!=0){
                Require(dst.Position+read<=e.Length,"Invalid compressed length");
                dst.Write(buf,0,read);
            }
        }
        Require(String.Equals(Hash(path),expected,StringComparison.OrdinalIgnoreCase),"Checksum mismatch for "+e.FullName);
    }
    static string Install(string zip,string pin,bool interactive) {
        if(Directory.Exists(zip)) zip=Path.Combine(zip,Archive);
        zip=Path.GetFullPath(zip);
        string exe=Path.Combine(Root,Exe),doc=Path.Combine(Root,License);
        Require(File.Exists(Path.Combine(Root,"smooth.exe")),"Place this tool next to smooth.exe.");
        string bin=Temp(Root),txt=Temp(Root),prev=Temp(Root)+".zip",oldBin=Temp(Root),oldTxt=Temp(Root);
        try {
            string version;
            using(var f=File.OpenRead(zip)){
                if(pin!=null) Require(String.Equals(Hash(f),pin,StringComparison.OrdinalIgnoreCase),"Unexpected package SHA-256.");
                f.Position=0;
                using(var z=new ZipArchive(f,ZipArchiveMode.Read)){
                    Require(z.Entries.Count==3,"Unexpected archive contents.");
                    Dictionary<string,object> m;
                    using(var r=new StreamReader(Entry(z,Meta,65536).Open()))
                        m=Json.Deserialize<Dictionary<string,object>>(r.ReadToEnd());
                    version=Protocol(m);
                    Require(Value(m,"product")=="PetCursor" && Value(m,"arch")=="x64","Expected PetCursor x64.");
                    Extract(Entry(z,Exe,128*1024*1024),bin,Value(m,"sha256"));
                    Extract(Entry(z,License,1024*1024),txt,Value(m,"licenseHash"));
                }
            }
            using(var r=new BinaryReader(File.OpenRead(bin))){
                Require(r.ReadUInt16()==0x5a4d,"Invalid application.");
                r.BaseStream.Position=60;
                r.BaseStream.Position=r.ReadUInt32();
                Require(r.ReadUInt32()==0x4550 && r.ReadUInt16()==0x8664,"Expected x64 executable.");
            }
            bool exists=File.Exists(exe),hasDoc=File.Exists(doc);
            if(exists && hasDoc && Hash(exe)==Hash(bin) && Hash(doc)==Hash(txt))
                return "Already current ("+version+").";
            if(interactive && MessageBox.Show("Install PetCursor "+version+"?\n\n"+zip+"\n\nOnly use packages from a trusted developer. Disable PetCursor in Smooth first.","SmoothPet",MessageBoxButtons.OKCancel,MessageBoxIcon.Question)!=DialogResult.OK) return null;
            if(exists){
                Require(hasDoc,"Missing PetCursor-LICENSE.txt in this folder.");
                Pack(exe,doc,"previous",prev);
            }
            Commit(bin,exe,oldBin);
            try {
                Commit(txt,doc,oldTxt);
                if(exists)Commit(prev,Backup,null);
            } catch {
                if(exists) File.Replace(oldBin,exe,null); else File.Delete(exe);
                if(File.Exists(oldTxt)) File.Replace(oldTxt,doc,null);
                else if(!hasDoc) File.Delete(doc);
                throw;
            }
            File.Delete(oldBin);File.Delete(oldTxt);
            return "Installed PetCursor "+version+". Enable PetCursor in Smooth.";
        } finally {File.Delete(bin);File.Delete(txt);File.Delete(prev);}
    }
    static string Choose(){
        string source=Path.Combine(Root,"PetCursor-Source.txt");
        if(File.Exists(source))return File.ReadAllText(source).Trim();
        using(var d=new OpenFileDialog{Title="Select a trusted PetCursor release",Filter="PetCursor package|*.zip"})
            return d.ShowDialog()==DialogResult.OK?d.FileName:null;
    }
    [STAThread]
    static int Main(string[] args){
        bool gui=args.Length==0 || (args.Length==1 && args[0]!="--rollback");
        string msg;
        try {
            if(args.Length==4 && args[0]=="--pack"){
                string bin=Path.GetFullPath(args[1]),dest=Path.GetFullPath(args[3]);
                Pack(bin,args[2],Probe(bin),dest);
                msg="Published "+dest+"\nSHA-256 "+Hash(dest);
            }else{
                string zip;
                if(args.Length==0)zip=Choose();
                else if(args.Length==1)zip=args[0]=="--rollback"||args[0]=="--restore"?Backup:args[0];
                else if((args.Length==2||args.Length==3)&&args[0]=="--install")zip=args[1];
                else throw new Exception("Use --install package.zip [SHA256] or --rollback");
                if(String.IsNullOrWhiteSpace(zip))return 0;
                msg=Install(zip,args.Length==3?args[2]:null,gui);
            }
            if(msg!=null){if(gui)MessageBox.Show(msg,"SmoothPet");else Console.WriteLine(msg);}
            return 0;
        }catch(Exception ex){
            msg=ex.Message+"\nDisable PetCursor before replacing it.";
            if(gui)MessageBox.Show(msg,"SmoothPet",MessageBoxButtons.OK,MessageBoxIcon.Error);else Console.Error.WriteLine(msg);
            return 1;
        }
    }
}
