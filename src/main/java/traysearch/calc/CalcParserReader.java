/*
 * CalcParserReader.java
 *
 * Created on 19 de noviembre de 2006, 12:56
 *
 * This program is the legal property of its developers, whose names are
 * listed with this program.  Please refer to the COPYRIGHT file distributed
 * with this source distribution.
 *
 * This program is free software; you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation; either version 2 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program; if not, write to the Free Software
 * Foundation, Inc., 59 Temple Place, Suite 330, Boston, MA  02111-1307  USA
 */

package traysearch.calc;

import java.io.File;
import java.io.FileNotFoundException;
import java.io.FileReader;
import java.io.IOException;
import java.io.Reader;
import java.io.StringReader;
import java.nio.CharBuffer;

/**
 * @author Ismael
 */
public class CalcParserReader extends Reader
{
    final char endChar = 0;
    final Reader r;

    boolean finalizedStream = false;
    
    public CalcParserReader(String s)
    {
        this.r = new StringReader(s);
    }
    
    public CalcParserReader(File f, char endChar) throws FileNotFoundException
    {
        this.r = new FileReader(f);
    }
    
    public boolean validChar(char c)
    {
        return c == '\t' || c == '\r' || c == '\n' || (c >= 32 && c < 127);
    }
    
    @Override
    public void close() throws IOException
    {
        this.r.close();
    }
    
    @Override
    public void mark(int readAheadLimit) throws IOException
    {
        this.r.mark(readAheadLimit);
    }
    
    @Override
    public boolean markSupported()
    {
        return this.r.markSupported();
    }
    
    @Override
    public int read() throws IOException
    {
        if (this.r.ready())
        {
            int c = read();
            
            if (!this.validChar((char) c))
                throw new IOException("Invalid char '" + c + "'");
            
            return c;
        }
        else
        {
            if (this.finalizedStream)
                throw new IOException("Unexpected end of file");

            this.finalizedStream = true;
            
            return this.endChar;
        }
    }
    
    @Override
    public int read(char[] cbuf) throws IOException
    {
        int readlen = r.read(cbuf);
        
        for (int i=0; i<readlen; i++)
        {
            if (!validChar(cbuf[i]))
                throw new IOException("Invalid char '" + cbuf[i] + "'");
        }

        if (readlen >= 0 && readlen < cbuf.length)
        {
            if (this.finalizedStream)
                throw new IOException("Unexpected end of file");

            this.finalizedStream = true;
            
            cbuf[readlen] = this.endChar;

            return readlen + 1;
        }
        
        return readlen;
    }
    
    @Override
    public int read(char[] cbuf, int off, int len) throws IOException
    {
        int readlen = this.r.read(cbuf, off, len);
        
        for (int i=off; i<readlen; i++)
        {
            if (!validChar(cbuf[i]))
                throw new IOException("Invalid char '" + cbuf[i] + "'");
        }

        if (readlen >= 0 && readlen < len)
        {
            if (this.finalizedStream)
                throw new IOException("Unexpected end of file");

            this.finalizedStream = true;
            
            cbuf[off + readlen] = this.endChar;

            return readlen + 1;
        }
        
        return readlen;
    }
    
    @Override
    public int read(CharBuffer target) throws IOException
    {
        int readlen = r.read(target);
        
        for (int i=0; i<readlen; i++)
        {
            if (!validChar(target.get(i)))
                throw new IOException("Invalid char '" + target.get(i) + "'");
        }

        if (readlen > 0 && readlen < target.length())
        {
            if (this.finalizedStream)
                throw new IOException("Unexpected end of file");

            this.finalizedStream = true;
            
            target.put(readlen, this.endChar);

            return readlen + 1;
        }

        return readlen;
    }
    
    @Override
    public boolean ready() throws IOException
    {
        return !this.finalizedStream;
    }
    
    @Override
    public void reset() throws IOException
    {
        this.r.reset();
    }
    
    @Override
    public long skip(long n) throws IOException
    {
        return this.r.skip(n);
    }
}
